//! Ranked, read-only account and transfer preflight. Probes inspect at most
//! the first 16 response bytes. Only `verify` asserts full local integrity.
use crate::{Cache, account::Account, local::Archive};
use anyhow::{Context, Result, ensure};
use reqwest::StatusCode;
use reqwest::blocking::Response;
use reqwest::header::{ACCEPT_ENCODING, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use serde::Serialize;
use std::io::Read;
use std::path::PathBuf;

#[derive(Debug, Serialize)]
pub struct Access {
    pub rank: usize,
    pub id: String,
    pub method: &'static str,
    pub status: &'static str,
    pub terms: String,
    pub directory: Option<PathBuf>,
    pub bytes: Option<u64>,
    /// Bytes in missing files. Partial files are budgeted at full size in case
    /// the server restarts the transfer. No credit for missing archive receipts.
    pub remaining_bytes: Option<u64>,
    pub max_bytes: u64,
    pub hint: String,
}

impl Cache {
    /// Plan in catalogue order, or check that the current account can open
    /// the actual download endpoint. Never writes files or accepts terms.
    pub fn access(&self, id: &str, probe: bool) -> Result<Access> {
        let d = self.catalog().get(id)?;
        let mut entry = Access {
            rank: d.download.rank,
            id: id.into(),
            method: "pinned",
            status: "public",
            terms: d.info.source.clone(),
            directory: None,
            bytes: None,
            remaining_bytes: None,
            max_bytes: self.max_bytes,
            hint: String::new(),
        };
        if let Some(source) = &d.native {
            let plan = self.plan(id)?;
            entry.terms.clone_from(&source.terms);
            entry.bytes = Some(plan.bytes);
            entry.remaining_bytes = Some(plan.missing_bytes());
            if entry.remaining_bytes != Some(0)
                && let Some(sample) = &source.sample
            {
                entry.hint = format!(
                    "Small download: make sample ID={id} ({} B · {})",
                    sample.bytes, sample.name
                );
            }
            entry.status = if probe {
                for pin in source.files.values() {
                    let response = self
                        .client
                        .get(&pin.url)
                        .header(ACCEPT_ENCODING, "identity")
                        .header(RANGE, "bytes=0-15")
                        .timeout(std::time::Duration::from_secs(30))
                        .send()
                        .map_err(reqwest::Error::without_url)?;
                    prefix(response, Some(pin.bytes), false)?;
                }
                "reachable"
            } else if entry.remaining_bytes == Some(0) {
                "on disk"
            } else {
                "public"
            };
            entry.directory = Some(plan.directory);
        } else {
            let archive = Archive::for_dataset(d, &self.root).context("no download route")?;
            entry.method = if archive.slug.is_some() {
                "kaggle"
            } else {
                "onedrive"
            };
            entry.terms.clone_from(&archive.terms);
            let cached = archive.cached_size()?;
            if !probe && cached.is_some() {
                entry.status = "on disk";
                entry.bytes = cached;
            } else if archive.original.is_file() && (!probe || archive.slug.is_none()) {
                entry.status = "local ZIP";
                entry.bytes = Some(archive.original.metadata()?.len());
                entry.hint = archive.original.display().to_string();
            } else {
                match Account::load(archive.slug)? {
                    Some(account) if probe => {
                        let response = account.request(&self.client, true)?;
                        entry.bytes = prefix(response, None, true)?;
                        entry.status = "reachable";
                    }
                    Some(_) => entry.status = "configured",
                    None => {
                        entry.status = if archive.slug.is_some() {
                            "needs token"
                        } else {
                            "needs ZIP"
                        };
                        entry.hint = archive.missing();
                    }
                }
            }
            entry.remaining_bytes = if cached.is_some() {
                Some(0)
            } else {
                entry.bytes
            };
            entry.directory = Some(archive.directory);
        }
        Ok(entry)
    }

    /// Free bytes on the cache filesystem after the data reserve. Ask the
    /// nearest existing ancestor when planning a brand-new cache.
    pub fn available_bytes(&self) -> Result<u64> {
        let absolute = std::path::absolute(&self.root)?;
        for parent in absolute.ancestors() {
            if parent.try_exists()? {
                ensure!(parent.is_dir(), "cache root or parent is not a directory");
                return Ok(fs2::available_space(parent)?.saturating_sub(crate::download::RESERVE));
            }
        }
        anyhow::bail!("could not find the cache filesystem")
    }
}

pub(crate) fn prefix(response: Response, expected: Option<u64>, zip: bool) -> Result<Option<u64>> {
    let bytes = match response.status() {
        StatusCode::OK => response.content_length(),
        StatusCode::PARTIAL_CONTENT => {
            let content = response
                .headers()
                .get(CONTENT_RANGE)
                .context("missing Content-Range")?
                .to_str()?;
            let size = content
                .strip_prefix("bytes 0-15/")
                .context("unexpected probe range")?;
            Some(size.parse()?)
        }
        other => anyhow::bail!("download probe returned HTTP {other}"),
    };
    if let (Some(expected), Some(actual)) = (expected, bytes) {
        ensure!(
            expected == actual,
            "size changed: expected {expected}, received {actual}"
        );
    }
    if let Some(mime) = response.headers().get(CONTENT_TYPE) {
        ensure!(
            !mime.to_str()?.to_ascii_lowercase().contains("html"),
            "received HTML"
        );
    }
    let mut data = [0; 16];
    response
        .take(16)
        .read_exact(&mut data)
        .map_err(|_| anyhow::anyhow!("short probe response"))?;
    let text = String::from_utf8_lossy(&data)
        .trim_start()
        .to_ascii_lowercase();
    ensure!(
        !text.starts_with("<!doctype") && !text.starts_with("<html"),
        "received HTML"
    );
    ensure!(
        !zip || data.starts_with(b"PK\x03\x04"),
        "expected an original provider ZIP"
    );
    Ok(bytes)
}
