//! Original archives with account- or licence-dependent access. Their first
//! SHA-256 is a local receipt, never presented as a public reference pin.
use crate::{
    Artifact, Cache, Dataset, FileRecord, Receipt, State, account, download::MIB, transfer,
};
use anyhow::{Context, Result, bail, ensure};
use md5::Md5;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use zip::ZipArchive;

const MSLR_MD5: &str = "97c5d4e7c171e475c91d7031e4fd8e79";

pub(crate) struct Archive<'a> {
    id: &'a str,
    pub slug: Option<&'a str>,
    pub terms: String,
    pub original: PathBuf,
    pub directory: PathBuf,
    revision: &'static str,
    name: String,
    provider: &'static str,
    url: String,
}

impl<'a> Archive<'a> {
    pub fn for_dataset(dataset: &'a Dataset, root: &Path) -> Option<Self> {
        let id = dataset.info.id.as_str();
        let slug = dataset.download.competition.as_deref();
        let (provider, revision, name, url, terms) = if let Some(slug) = slug {
            (
                "Kaggle competition",
                "kaggle",
                format!("{slug}.zip"),
                account::kaggle_url(slug),
                format!("https://www.kaggle.com/competitions/{slug}/rules"),
            )
        } else if id == "mslr" {
            (
                "Microsoft Research",
                "web10k",
                "MSLR-WEB10K.zip".into(),
                "https://1drv.ms/u/s!AtsMfWUz5l8nbOIoJ6Ks0bEMp78".into(),
                dataset.info.source.clone(),
            )
        } else {
            return None;
        };
        Some(Self {
            id,
            slug,
            terms,
            provider,
            revision,
            url,
            original: root.join(id).join(&name),
            directory: root.join("raw").join(id).join(revision),
            name,
        })
    }

    pub fn cached_size(&self) -> Result<Option<u64>> {
        let file = self.directory.join(&self.name);
        if !file.try_exists()? || !self.directory.join("receipt.json").is_file() {
            return Ok(None);
        }
        let meta = file.symlink_metadata()?;
        ensure!(meta.is_file(), "expected a regular cached archive");
        Ok(Some(meta.len()))
    }

    fn cached(&self) -> Result<Receipt> {
        let mut receipt: Receipt = serde_json::from_reader(
            File::open(self.directory.join("receipt.json"))
                .context("missing local archive receipt")?
                .take(64 * 1024),
        )
        .context("invalid local archive receipt")?;
        ensure!(
            receipt.id == self.id
                && receipt.revision == self.revision
                && receipt.provider == self.provider
                && receipt.terms == self.terms,
            "local receipt refers to a different source"
        );
        let [record] = receipt.files.as_mut_slice() else {
            bail!("expected one original ZIP")
        };
        ensure!(
            record.url == self.url && record.bytes > 0,
            "unexpected local archive metadata"
        );
        // Never open a path supplied by the receipt, even after moving a cache.
        record.path = self.directory.join(&self.name);
        transfer::check(
            &record.path,
            &Artifact {
                bytes: record.bytes,
                sha256: record.sha256.clone(),
                url: self.url.clone(),
            },
        )?;
        record.state = State::Cached;
        Ok(receipt)
    }

    pub fn acquire(&self, cache: &Cache, offline: bool) -> Result<Receipt> {
        if self.directory.try_exists()? {
            return self.cached();
        }
        ensure!(
            !offline,
            "cache miss: {}; run atlas download {}",
            self.directory.display(),
            self.id
        );
        let original = self.original.try_exists()?;
        let account = if original {
            None
        } else {
            Some(account::Account::load(self.slug)?.with_context(|| self.missing())?)
        };
        let parent = self.directory.parent().unwrap();
        fs::create_dir_all(parent)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(parent.join(".lock"))?;
        lock.try_lock()
            .context("another acquisition is in progress")?;
        if self.directory.try_exists()? {
            return self.cached();
        }
        let reserve = fs2::available_space(parent)?.saturating_sub(crate::download::RESERVE);
        let stage = tempfile::Builder::new()
            .prefix(".incoming-")
            .tempdir_in(parent)?;
        let path = stage.path().join(&self.name);
        let limit = cache.max_bytes.min(reserve);
        let (bytes, sha256, state, retrieved_at) = if let Some(account) = account {
            let mut attempt = 0;
            let (bytes, sha) = loop {
                let result = account.request(&cache.client, false).and_then(|response| {
                    let length = response.content_length();
                    stage_zip(
                        response,
                        length,
                        limit,
                        &path,
                        (self.id == "mslr").then_some(MSLR_MD5),
                    )
                });
                match result {
                    Ok(saved) => break saved,
                    Err(e) if attempt < 2 && transfer::temporary(&e) => {
                        std::thread::sleep(std::time::Duration::from_millis(300 << attempt));
                        attempt += 1;
                    }
                    Err(e) => return Err(e),
                }
            };
            (
                bytes,
                sha,
                State::Downloaded,
                Some(OffsetDateTime::now_utc().format(&Rfc3339)?),
            )
        } else {
            let meta = self.original.symlink_metadata()?;
            ensure!(meta.is_file(), "expected a regular archive file");
            let (bytes, sha) = stage_zip(
                File::open(&self.original)?,
                Some(meta.len()),
                limit,
                &path,
                (self.id == "mslr").then_some(MSLR_MD5),
            )?;
            (bytes, sha, State::Imported, None)
        };
        validate_zip(&path, self.id)?;
        let receipt = Receipt {
            id: self.id.into(),
            revision: self.revision.into(),
            provider: self.provider.into(),
            terms: self.terms.clone(),
            files: vec![FileRecord {
                path: self.directory.join(&self.name),
                bytes,
                sha256,
                url: self.url.clone(),
                state,
                retrieved_at,
            }],
        };
        let mut file = File::create(stage.path().join("receipt.json"))?;
        serde_json::to_writer_pretty(&mut file, &receipt)?;
        writeln!(file)?;
        file.sync_all()?;
        drop(file);
        fs::rename(stage.path(), &self.directory)?;
        Ok(receipt)
    }

    pub fn missing(&self) -> String {
        if self.slug.is_some() {
            account::missing().into()
        } else {
            format!(
                "review {} then set MSLR_WEB10K_URL or save the original ZIP to {}",
                self.terms,
                self.original.display()
            )
        }
    }
}

fn stage_zip(
    mut input: impl Read,
    length: Option<u64>,
    limit: u64,
    path: &Path,
    expected_md5: Option<&str>,
) -> Result<(u64, String)> {
    if let Some(bytes) = length {
        ensure!(
            bytes <= limit,
            "{bytes} bytes exceed the transfer or free-space limit ({limit} bytes); allow at least --max-mib {} and a 256 MiB reserve",
            bytes.div_ceil(MIB)
        );
    }
    let mut file = File::create(path)?;
    let mut sha = Sha256::new();
    let mut md5 = expected_md5.map(|_| Md5::new());
    let mut bytes = 0;
    let mut block = vec![0; 128 * 1024];
    loop {
        // Do not propagate transport errors containing expiring storage URLs.
        let count = input
            .read(&mut block)
            .map_err(|err| io::Error::new(err.kind(), "archive transfer interrupted"))?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        ensure!(
            bytes <= limit,
            "archive exceeds the transfer or free-space limit ({limit} bytes)"
        );
        let chunk = &block[..count];
        file.write_all(chunk)?;
        sha.update(chunk);
        if let Some(md5) = &mut md5 {
            md5.update(chunk);
        }
    }
    ensure!(
        bytes > 0 && length.is_none_or(|n| n == bytes),
        "empty or truncated archive"
    );
    if let (Some(expected), Some(md5)) = (expected_md5, md5) {
        ensure!(
            format!("{:x}", md5.finalize()) == expected,
            "Microsoft WEB10K MD5 mismatch"
        );
    }
    file.sync_all()?;
    Ok((bytes, format!("{:x}", sha.finalize())))
}

// Inspect members without extracting them. Some older Kaggle competitions
// package individual CSVs as nested ZIPs inside the download-all archive.
fn validate_zip(path: &Path, id: &str) -> Result<()> {
    let mut archive = ZipArchive::new(File::open(path)?).context("expected an original ZIP")?;
    let required: &[&str] = match id {
        "ames" | "santander" | "porto" => &["train.csv", "test.csv"],
        "credit" => &[
            "application_train.csv",
            "application_test.csv",
            "bureau.csv",
        ],
        "rossmann" => &["train.csv", "test.csv", "store.csv"],
        "ieee" => &[
            "train_transaction.csv",
            "test_transaction.csv",
            "train_identity.csv",
            "test_identity.csv",
        ],
        "m5" => &[
            "calendar.csv",
            "sell_prices.csv",
            "sales_train_validation.csv",
            "sales_train_evaluation.csv",
        ],
        "otto" => &["train.jsonl", "test.jsonl"],
        "mslr" => &["train.txt", "vali.txt", "test.txt"],
        _ => bail!("unsupported archive layout: {id}"),
    };
    let mut names = HashSet::new();
    let mut expanded = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?;
        ensure!(
            entry.enclosed_name().is_some()
                && !entry.is_symlink()
                && !name.contains(['\\', ':'])
                && !name.split('/').any(|s| s == ".."),
            "unsafe archive member"
        );
        if entry.is_dir() {
            continue;
        }
        let base = name.rsplit('/').next().unwrap().to_ascii_lowercase();
        if entry.size() > 0 {
            names.insert(base);
        }
        expanded = expanded
            .checked_add(entry.size())
            .context("ZIP size overflow")?;
        ensure!(
            expanded <= 64 * 1024 * MIB,
            "unexpectedly large expanded archive"
        );
        // Reading to EOF checks every member's CRC, including unselected files.
        let size = entry.size();
        ensure!(
            io::copy(&mut entry.by_ref().take(size + 1), &mut io::sink())? == size,
            "unexpected decompressed size"
        );
    }
    for &name in required {
        let stem = name.split('.').next().unwrap();
        ensure!(
            names.contains(name)
                || names.contains(&format!("{name}.zip"))
                || names.contains(&format!("{stem}.zip")),
            "missing {name} in the {id} archive"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn zip_at(path: &Path, names: &[&str]) -> Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let mut writer = ZipWriter::new(File::create(path)?);
        for &name in names {
            writer.start_file(name, SimpleFileOptions::default())?;
            writer.write_all(b"example")?;
        }
        writer.finish()?;
        Ok(())
    }

    #[test]
    fn import_is_atomic_offline_and_detects_cache_damage() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let cache = Cache::new(temp.path())?;
        let catalog = cache.catalog();
        let ames = Archive::for_dataset(catalog.get("ames")?, temp.path()).unwrap();
        for names in [&["../train.csv", "test.csv"], &["train.csv", "other.csv"]] {
            zip_at(&ames.original, names)?;
            assert!(cache.download("ames").is_err());
            assert!(!ames.directory.exists());
        }
        zip_at(&ames.original, &["train.csv", "test.csv"])?;
        assert_eq!(cache.access("ames", false)?.status, "local ZIP");
        let saved = cache.download("ames")?;
        assert_eq!(saved.files[0].state, State::Imported);
        fs::remove_file(ames.original)?;
        assert_eq!(cache.verify("ames")?.files[0].state, State::Cached);
        assert_eq!(
            cache.download("ames")?.files[0].sha256,
            saved.files[0].sha256
        );
        let file = &saved.files[0].path;
        let mut data = fs::read(file)?;
        data[20] ^= 1;
        fs::write(file, &data)?;
        assert!(
            cache
                .verify("ames")
                .unwrap_err()
                .to_string()
                .contains("SHA-256")
        );
        assert!(cache.download("ames").is_err());
        assert_eq!(fs::read(file)?, data);
        Ok(())
    }

    #[test]
    fn enforces_the_cap_and_microsoft_digest_before_promotion() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let cache = Cache::new(temp.path())?;
        let mslr = Archive::for_dataset(cache.catalog().get("mslr")?, temp.path()).unwrap();
        zip_at(&mslr.original, &["train.txt", "vali.txt", "test.txt"])?;
        assert!(
            cache
                .download("mslr")
                .unwrap_err()
                .to_string()
                .contains("MD5")
        );
        let tiny = Cache::new(temp.path())?.with_max_bytes(10);
        assert!(
            tiny.download("mslr")
                .unwrap_err()
                .to_string()
                .contains("limit")
        );
        assert!(!mslr.directory.exists());
        assert!(
            stage_zip(
                &b"01234567890"[..],
                None,
                10,
                &temp.path().join("chunked"),
                None
            )
            .is_err()
        );
        Ok(())
    }
}
