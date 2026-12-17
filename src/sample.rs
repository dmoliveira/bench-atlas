//! Named development slices live outside the full cache. Ranged samples pin
//! both the compressed input and the exact bytes exported by the decoder.
use crate::{
    Artifact, Cache, Source,
    catalog::{component, valid_digest},
    download::{MIB, RESERVE},
    transfer,
};
use anyhow::{Context, Result, ensure};
use flate2::read::{DeflateDecoder, GzDecoder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub name: String,
    pub description: String,
    /// Maximum compressed input bytes, independent of the full edition.
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    range: Option<Range>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Range {
    file: String,
    start: u64,
    sha256: String,
    decoder: Decoder,
    outputs: BTreeMap<String, Output>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Decoder {
    GzipPrefix,
    TarGzip,
    TarXz,
    Deflate,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Output {
    #[serde(skip_serializing_if = "Option::is_none")]
    member: Option<String>,
    bytes: u64,
    sha256: String,
}

#[derive(Debug, Serialize)]
pub struct SamplePlan<'a> {
    pub id: &'a str,
    pub revision: &'a str,
    pub terms: &'a str,
    pub sample: &'a Sample,
    pub directory: PathBuf,
    pub output_bytes: u64,
    /// For a range, URLs refer to the parent archive. Sizes and SHA-256
    /// values here always identify the finished local files.
    pub outputs: BTreeMap<String, Artifact>,
}

impl Sample {
    pub(crate) fn outputs(&self, source: &Source) -> Result<BTreeMap<String, Artifact>> {
        ensure!(
            component(&self.name)
                && !self.description.trim().is_empty()
                && self.bytes > 0
                && self.bytes < source.bytes(),
            "invalid sample definition"
        );
        let mut outputs = BTreeMap::new();
        if let Some(r) = &self.range {
            let pin = source.files.get(&r.file).context("unknown range source")?;
            let tar = matches!(r.decoder, Decoder::TarGzip | Decoder::TarXz);
            ensure!(
                self.files.is_empty()
                    && self.bytes <= 16 * MIB
                    && r.start
                        .checked_add(self.bytes)
                        .is_some_and(|end| end <= pin.bytes)
                    && valid_digest(&r.sha256)
                    && !r.outputs.is_empty()
                    && (tar || r.outputs.len() == 1),
                "invalid sample range"
            );
            for (name, item) in &r.outputs {
                ensure!(
                    component(name)
                        && name != "receipt.json"
                        && item.bytes > 0
                        && item.bytes <= 64 * MIB
                        && valid_digest(&item.sha256)
                        && item.member.is_some() == tar
                        && item
                            .member
                            .as_ref()
                            .is_none_or(|p| p.split('/').all(component)),
                    "invalid sample output: {name}"
                );
                outputs.insert(
                    name.clone(),
                    Artifact {
                        url: pin.url.clone(),
                        bytes: item.bytes,
                        sha256: item.sha256.clone(),
                    },
                );
            }
        } else {
            for name in &self.files {
                let pin = source.files.get(name).context("unknown sample file")?;
                ensure!(
                    name != "receipt.json" && outputs.insert(name.clone(), pin.clone()).is_none(),
                    "invalid or repeated sample file"
                );
            }
            ensure!(
                outputs.values().map(|f| f.bytes).sum::<u64>() == self.bytes,
                "sample size disagrees with selected files"
            );
        }
        Ok(outputs)
    }
}

impl Cache {
    /// Inspect a named slice without requiring the original full release.
    pub fn sample_plan(&self, id: &str) -> Result<SamplePlan<'_>> {
        let plan = self.plan(id)?;
        let source = plan.source;
        let sample = source
            .sample
            .as_ref()
            .with_context(|| format!("no sample for {id}"))?;
        let outputs = sample.outputs(source)?;
        Ok(SamplePlan {
            id: plan.id,
            revision: &source.revision,
            terms: &source.terms,
            sample,
            directory: self
                .root
                .join("samples")
                .join(plan.id)
                .join(&source.revision)
                .join(&sample.name),
            output_bytes: outputs.values().map(|p| p.bytes).sum(),
            outputs,
        })
    }

    /// Check each output against the embedded sample pins, offline.
    pub fn verify_sample(&self, id: &str) -> Result<SamplePlan<'_>> {
        let plan = self.sample_plan(id)?;
        plan.check(&plan.directory)?;
        Ok(plan)
    }

    /// Reuse local inputs when available. Publish all sample files together
    /// only after verifying their final lengths and SHA-256 values.
    pub fn download_sample(&self, id: &str) -> Result<SamplePlan<'_>> {
        let plan = self.sample_plan(id)?;
        if plan.directory.try_exists()? {
            plan.check(&plan.directory)?;
            return Ok(plan);
        }
        ensure!(
            plan.sample.bytes <= self.max_bytes,
            "sample exceeds limit; review MAX_MIB={}",
            plan.sample.bytes.div_ceil(MIB)
        );
        let parent = plan.directory.parent().unwrap();
        fs::create_dir_all(parent)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(parent.join(".lock"))?;
        lock.try_lock()
            .context("another sample transfer is in progress")?;
        ensure!(
            fs2::available_space(parent)?.saturating_sub(RESERVE) >= plan.output_bytes,
            "not enough space for the sample and a 256 MiB reserve"
        );
        let stage = tempfile::tempdir_in(parent)?;
        let full = self.plan(id)?;
        if let Some(range) = &plan.sample.range {
            let pin = &full.source.files[&range.file];
            let path = full.directory.join(&range.file);
            let bytes = if path.try_exists()? {
                let meta = path.symlink_metadata()?;
                ensure!(
                    meta.is_file() && meta.len() == pin.bytes,
                    "incorrect local source size"
                );
                let mut input = File::open(path)?;
                input.seek(SeekFrom::Start(range.start))?;
                let mut data = vec![0; plan.sample.bytes.try_into()?];
                input.read_exact(&mut data)?;
                data
            } else {
                transfer::range(&self.client, pin, range.start, plan.sample.bytes)?
            };
            range.decode(&bytes, stage.path())?;
        } else {
            for (name, pin) in &plan.outputs {
                let raw = full.directory.join(name);
                let dest = stage.path().join(name);
                if raw.try_exists()? {
                    transfer::check(&raw, pin)?;
                    fs::copy(raw, dest)?;
                } else {
                    transfer::fetch(&self.client, pin, &dest)?;
                }
            }
        }
        plan.check(stage.path())?;
        serde_json::to_writer_pretty(File::create(stage.path().join("receipt.json"))?, &plan)?;
        fs::rename(stage.path(), &plan.directory)?;
        Ok(plan)
    }
}

impl SamplePlan<'_> {
    fn check(&self, dir: &Path) -> Result<()> {
        for (name, pin) in &self.outputs {
            transfer::check(&dir.join(name), pin)?;
        }
        Ok(())
    }
}

impl Range {
    fn decode(&self, data: &[u8], dir: &Path) -> Result<()> {
        ensure!(
            format!("{:x}", Sha256::digest(data)) == self.sha256,
            "compressed sample SHA-256 mismatch"
        );
        match self.decoder {
            Decoder::TarGzip => self.members(GzDecoder::new(data), dir),
            Decoder::TarXz => self.members(lzma_rust2::XzReader::new(data, false), dir),
            Decoder::GzipPrefix | Decoder::Deflate => {
                let (name, output) = self.outputs.first_key_value().unwrap();
                let mut dest = File::create(dir.join(name))?;
                // A prefix deliberately ends before the gzip trailer. For a
                // complete ZIP member require EOF at the exact decoded length.
                let bytes = match self.decoder {
                    Decoder::GzipPrefix => {
                        io::copy(&mut GzDecoder::new(data).take(output.bytes), &mut dest)?
                    }
                    _ => io::copy(
                        &mut DeflateDecoder::new(data).take(output.bytes + 1),
                        &mut dest,
                    )?,
                };
                ensure!(bytes == output.bytes, "unexpected decoded sample size");
                Ok(())
            }
        }
    }

    fn members(&self, input: impl Read, dir: &Path) -> Result<()> {
        let mut remaining = self.outputs.len();
        let mut tar = tar::Archive::new(input.take(64 * MIB));
        for item in tar.entries()? {
            let mut item = item?;
            let path = item.path()?;
            let path = path.strip_prefix(".").unwrap_or(&path);
            let Some((name, output)) = self
                .outputs
                .iter()
                .find(|(_, spec)| spec.member.as_deref().map(Path::new) == Some(path))
            else {
                continue;
            };
            ensure!(
                item.header().entry_type().is_file() && item.size() == output.bytes,
                "unexpected TAR member for {name}"
            );
            // Only the reviewed output component is ever used as a filename.
            io::copy(&mut item, &mut File::create_new(dir.join(name))?)?;
            remaining -= 1;
            if remaining == 0 {
                return Ok(());
            }
        }
        anyhow::bail!("sample missing {remaining} expected TAR members")
    }
}
