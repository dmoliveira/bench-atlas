use crate::{Catalog, Dataset, Source, transfer};
use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

pub(crate) const MIB: u64 = 1024 * 1024;
pub(crate) const RESERVE: u64 = 256 * MIB;
/// Default per-workload transfer limit, before decompression.
pub const DEFAULT_MAX_MIB: u32 = 128;

/// Paths and sizes are known before opening any files or making network requests.
#[derive(Debug, Serialize)]
pub struct Plan<'a> {
    pub id: &'a str,
    pub source: &'a Source,
    pub directory: PathBuf,
    pub bytes: u64,
    pub max_bytes: u64,
}

impl Plan<'_> {
    pub fn missing_bytes(&self) -> u64 {
        self.source
            .files
            .iter()
            .filter(|(name, _)| !self.directory.join(name).is_file())
            .map(|(_, artifact)| artifact.bytes)
            .sum()
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Downloaded,
    Imported,
    Cached,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileRecord {
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
    pub url: String,
    pub state: State,
    /// None if this cache was populated outside Bench Atlas.
    pub retrieved_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub id: String,
    pub revision: String,
    pub provider: String,
    pub terms: String,
    pub files: Vec<FileRecord>,
}

/// Versioned, hash-checked cache. The default limit is 128 MiB per workload.
///
/// ```no_run
/// use bench_atlas::Cache;
/// let cache = Cache::new("data")?;
/// let receipt = cache.download("bike")?;
/// println!("{}", receipt.files[0].path.display());
/// cache.verify("bike")?; // offline
/// # Ok::<(), anyhow::Error>(())
/// ```
pub struct Cache {
    pub(crate) root: PathBuf,
    catalog: Catalog,
    pub(crate) max_bytes: u64,
    pub(crate) client: Client,
}

impl Cache {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        Ok(Self {
            root: root.as_ref().to_owned(),
            catalog: Catalog::load()?,
            max_bytes: u64::from(DEFAULT_MAX_MIB) * MIB,
            client: transfer::client()?,
        })
    }

    pub fn with_max_bytes(mut self, bytes: u64) -> Self {
        self.max_bytes = bytes;
        self
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// Resolve a public or private cache location without reading credentials.
    pub fn raw_directory(&self, id: &str) -> Result<PathBuf> {
        let d = self.catalog.get(id)?;
        if let Some(archive) = crate::local::Archive::for_dataset(d, &self.root) {
            Ok(archive.directory)
        } else {
            Ok(self.plan(id)?.directory)
        }
    }

    pub fn plan(&self, id: &str) -> Result<Plan<'_>> {
        let dataset = self.catalog.get(id)?;
        let source = dataset.source()?;
        Ok(Plan {
            id: &dataset.info.id,
            directory: self.root.join("raw").join(id).join(&source.revision),
            source,
            bytes: source.bytes(),
            max_bytes: self.max_bytes,
        })
    }

    /// Read-only integrity check. No credential lookup, provider contact or writes.
    pub fn verify(&self, id: &str) -> Result<Receipt> {
        self.acquire(self.catalog.get(id)?, true)
    }

    /// Reuse valid files, import an original ZIP, or fetch a supported edition.
    pub fn download(&self, id: &str) -> Result<Receipt> {
        self.acquire(self.catalog.get(id)?, false)
    }

    fn acquire(&self, dataset: &Dataset, offline: bool) -> Result<Receipt> {
        if let Some(source) = crate::local::Archive::for_dataset(dataset, &self.root) {
            return source.acquire(self, offline);
        }
        let plan = self.plan(&dataset.info.id)?;
        let dir = &plan.directory;
        let source = plan.source;
        let _lock = if offline {
            None
        } else {
            let missing = plan.missing_bytes();
            ensure!(
                plan.bytes <= self.max_bytes || missing == 0,
                "{} bytes exceed the {} byte dataset limit; review the plan, then use MAX_MIB={} or --max-mib {}",
                plan.bytes,
                self.max_bytes,
                plan.bytes.div_ceil(MIB),
                plan.bytes.div_ceil(MIB)
            );
            fs::create_dir_all(dir)?;
            if missing > 0 {
                ensure!(
                    fs2::available_space(dir)?.saturating_sub(RESERVE) >= missing,
                    "not enough free disk space for {missing} missing bytes plus a 256 MiB reserve"
                );
            }
            let lock = File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(dir.join(".lock"))?;
            lock.try_lock()
                .context("another acquisition is in progress")?;
            Some(lock)
        };
        let record = dir.join("receipt.json");
        let prior: Option<Receipt> = fs::read(&record)
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok());
        let mut receipt = Receipt {
            id: plan.id.into(),
            revision: source.revision.clone(),
            provider: source.provider.clone(),
            terms: source.terms.clone(),
            files: Vec::new(),
        };
        for (name, pin) in &source.files {
            let mut path = dir.join(name);
            let legacy = self.root.join(name);
            let compatible = dataset.phase == "P1" && plan.id != "cancer";
            let mut retrieved_at = prior.as_ref().and_then(|r| {
                r.files
                    .iter()
                    .find(|f| f.sha256 == pin.sha256 && f.url == pin.url)
                    .and_then(|f| f.retrieved_at.clone())
            });
            let state = if path.try_exists()? {
                transfer::check(&path, pin)?;
                State::Cached
            } else if compatible && legacy.try_exists()? {
                transfer::check(&legacy, pin)?;
                retrieved_at = None;
                if offline {
                    path = legacy.clone();
                    State::Cached
                } else {
                    fs::hard_link(&legacy, &path).context("import legacy cache")?;
                    State::Imported
                }
            } else {
                ensure!(
                    !offline,
                    "cache miss: {}; run atlas download {}",
                    path.display(),
                    plan.id
                );
                ensure!(
                    fs2::available_space(dir)?.saturating_sub(RESERVE) >= pin.bytes,
                    "not enough free disk space for {} bytes plus a 256 MiB reserve",
                    pin.bytes
                );
                transfer::fetch(&self.client, pin, &path)
                    .with_context(|| format!("{} from {}", name, source.provider))?;
                retrieved_at = Some(OffsetDateTime::now_utc().format(&Rfc3339)?);
                State::Downloaded
            };
            if !offline && compatible && !legacy.try_exists()? {
                fs::hard_link(&path, &legacy).context("link Python cache")?;
            }
            receipt.files.push(FileRecord {
                path,
                state,
                retrieved_at,
                bytes: pin.bytes,
                sha256: pin.sha256.clone(),
                url: pin.url.clone(),
            });
        }
        if !offline {
            let mut temp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer_pretty(&mut temp, &receipt)?;
            writeln!(temp)?;
            temp.persist(record)?;
        }
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_and_offline_misses_do_not_touch_disk() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("new-cache");
        let cache = Cache::new(&root)?;
        assert_eq!(cache.plan("bike")?.bytes, 279_992);
        assert!(cache.verify("bike").is_err());
        assert!(cache.verify("ames").is_err());
        assert!(
            cache
                .download("rocket")
                .unwrap_err()
                .to_string()
                .contains("limit")
        );
        assert!(!root.exists());
        Ok(())
    }

    #[test]
    fn corrupt_legacy_file_is_never_overwritten() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let cache = Cache::new(temp.path())?;
        let path = temp.path().join("bike.zip");
        fs::write(&path, b"wrong")?;
        assert!(cache.download("bike").is_err());
        assert_eq!(fs::read(path)?, b"wrong");
        assert!(!cache.plan("bike")?.directory.join("bike.zip").exists());
        Ok(())
    }
}
