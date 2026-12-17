use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// A benchmark workload can refer to a specific edition or subset of a dataset.
#[derive(Debug, Deserialize, Serialize)]
pub struct Description {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub task: String,
    pub size: String,
    pub difficulty: String,
    pub metric: String,
    pub protocol: String,
    pub source: String,
}

/// Human-facing instructions. `command` is documentation, never executable input.
#[derive(Debug, Deserialize, Serialize)]
pub struct Guide {
    pub rank: usize,
    pub phase: String,
    pub split: String,
    pub shape: String,
    pub stat: String,
    pub transfer: String,
    pub access: String,
    /// Stable Kaggle identifier. Never derive the API target from a shell recipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub competition: Option<String>,
    pub command: String,
    pub evidence: String,
    pub reference: String,
    pub links: Vec<String>,
    pub baseline: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicates: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReferenceRun {
    pub id: String,
    pub train: usize,
    pub test: usize,
    pub features: usize,
    pub missing: usize,
    pub model: String,
    pub metric: String,
    pub score: f64,
    pub seconds: f64,
    pub python: String,
    pub sklearn: String,
    pub machine: String,
}

/// Editorial context for researchers planning a replication.
#[derive(Debug, Deserialize, Serialize)]
pub struct Research {
    pub steward: String,
    pub overview: String,
    pub design: String,
    pub reading: String,
    pub url: String,
}

#[derive(Deserialize)]
struct ResearchRow {
    id: String,
    #[serde(flatten)]
    notes: Research,
}

/// Pins describe the original response body, before any decompression.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub url: String,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub sha256: String,
}

/// How the selected archive was cross-checked with another release or registry.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub url: String,
    pub note: String,
}

/// Reviewed provider and exact files supported by the native SDK.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub provider: String,
    pub revision: String,
    pub terms: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<Verification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample: Option<crate::Sample>,
    pub files: BTreeMap<String, Artifact>,
}

impl Source {
    pub fn bytes(&self) -> u64 {
        self.files.values().map(|file| file.bytes).sum()
    }
}

#[derive(Debug, Serialize)]
pub struct Dataset {
    #[serde(flatten)]
    pub info: Description,
    pub phase: String,
    pub download: Guide,
    pub result: Option<ReferenceRun>,
    pub native: Option<Source>,
    pub research: Research,
}

impl Dataset {
    pub fn source(&self) -> Result<&Source> {
        self.native.as_ref().with_context(|| {
            format!(
                "{}: {}. See atlas inspect {} for provider instructions ({})",
                self.info.id, self.download.access, self.info.id, self.info.source
            )
        })
    }
}

/// Ranked registry embedded into the binary. No shell, external plugins or remote manifests.
#[derive(Debug)]
pub struct Catalog(Vec<Dataset>);

pub(crate) fn component(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
}

pub(crate) fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn https(value: &str) -> Result<()> {
    let url = reqwest::Url::parse(value)?;
    ensure!(
        url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none(),
        "expected public HTTPS URL"
    );
    Ok(())
}

fn resolve(source: &mut Source, guide: &Guide, checksums: &BTreeMap<String, String>) -> Result<()> {
    ensure!(component(&source.revision), "invalid revision");
    ensure!(!source.files.is_empty(), "missing files");
    https(&source.terms)?;
    if let Some(reference) = &source.verification {
        https(&reference.url)?;
        ensure!(
            !reference.note.trim().is_empty(),
            "missing verification method"
        );
    }
    let single = source.files.len() == 1;
    let mut total = 0u64;
    for (name, file) in &mut source.files {
        ensure!(component(name), "invalid filename {name}");
        https(&file.url)?;
        if single && file.bytes == 0 {
            file.bytes = guide.bytes.unwrap_or_default();
        }
        if single && let Some(digest) = &guide.sha256 {
            ensure!(
                file.sha256.is_empty() || file.sha256 == *digest,
                "conflicting pins for {name}"
            );
            file.sha256.clone_from(digest);
        }
        if let Some(digest) = checksums.get(name) {
            ensure!(
                file.sha256.is_empty() || file.sha256 == *digest,
                "conflicting pins for {name}"
            );
            file.sha256.clone_from(digest);
        }
        ensure!(
            file.bytes != 0 && valid_digest(&file.sha256),
            "missing or invalid length or SHA-256 for {name}"
        );
        total = total.checked_add(file.bytes).context("size overflow")?;
    }
    ensure!(
        Some(total) == guide.bytes,
        "files total {total} bytes, expected a matching download size"
    );
    if let Some(sample) = &source.sample {
        sample.outputs(source)?;
    }
    Ok(())
}

impl Catalog {
    pub fn load() -> Result<Self> {
        let mut guides: BTreeMap<String, Guide> =
            serde_json::from_str(include_str!("../downloads.json"))?;
        let mut sources: BTreeMap<String, Source> =
            serde_json::from_str(include_str!("../sources.json"))?;
        let checksums = serde_json::from_str(include_str!("../checksums.json"))?;
        let mut notes = BTreeMap::new();
        let mut research_reader = csv::ReaderBuilder::new()
            .delimiter(b'|')
            .from_reader(include_bytes!("../research.psv").as_slice());
        for row in research_reader.deserialize::<ResearchRow>() {
            let row = row?;
            https(&row.notes.url)?;
            ensure!(
                notes.insert(row.id, row.notes).is_none(),
                "duplicate research record"
            );
        }
        let runs: Vec<ReferenceRun> = serde_json::from_str(include_str!("../docs/results.json"))?;
        let mut results = BTreeMap::new();
        for run in runs {
            ensure!(
                results.insert(run.id.clone(), run).is_none(),
                "duplicate result"
            );
        }
        let mut rows = Vec::new();
        let mut ids = HashSet::new();
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'|')
            .from_reader(include_bytes!("../catalogue.psv").as_slice());
        for row in reader.deserialize() {
            let info: Description = row?;
            let id = &info.id;
            ensure!(
                component(id) && ids.insert(id.clone()),
                "invalid or duplicate ID {id}"
            );
            let guide = guides
                .remove(id)
                .with_context(|| format!("missing guide: {id}"))?;
            for url in [&info.source, &guide.reference]
                .into_iter()
                .chain(&guide.links)
            {
                https(url).with_context(|| format!("{id}: invalid link"))?;
            }
            if let Some(cleaner) = guide.extra.get("cleaning_reference") {
                https(cleaner["url"].as_str().context("missing cleaner URL")?)
                    .with_context(|| format!("{id}: invalid cleaning reference"))?;
            }
            let mut native = sources.remove(id);
            ensure!(
                usize::from(native.is_some())
                    + usize::from(guide.competition.is_some())
                    + usize::from(id == "mslr")
                    == 1,
                "{id}: expected exactly one supported acquisition route"
            );
            ensure!(
                guide.competition.is_some() == (guide.access == "Kaggle competition"),
                "missing or unexpected competition: {id}"
            );
            if let Some(slug) = &guide.competition {
                let page = format!("https://www.kaggle.com/competitions/{slug}");
                ensure!(
                    !slug.is_empty()
                        && slug
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                        && std::iter::once(&info.source)
                            .chain(&guide.links)
                            .any(|url| url == &page || url.starts_with(&format!("{page}/"))),
                    "unexpected competition slug: {id}"
                );
            }
            if let Some(source) = &mut native {
                resolve(source, &guide, &checksums)
                    .with_context(|| format!("invalid source: {id}"))?;
            }
            rows.push(Dataset {
                phase: guide.phase.clone(),
                download: guide,
                result: results.remove(id),
                research: notes
                    .remove(id)
                    .with_context(|| format!("missing research brief: {id}"))?,
                native,
                info,
            });
        }
        ensure!(
            guides.is_empty() && results.is_empty() && sources.is_empty() && notes.is_empty(),
            "orphaned metadata"
        );
        rows.sort_by_key(|row| row.download.rank);
        for (i, row) in rows.iter().enumerate() {
            ensure!(
                row.download.rank == i + 1,
                "ranks must be unique and contiguous"
            );
        }
        Ok(Self(rows))
    }

    pub fn datasets(&self) -> &[Dataset] {
        &self.0
    }

    pub fn get(&self, id: &str) -> Result<&Dataset> {
        self.0
            .iter()
            .find(|d| d.info.id == id)
            .with_context(|| format!("unknown dataset '{id}'; see atlas list"))
    }

    /// `native` selects pinned sources and `kaggle` the eight competitions.
    pub fn select(&self, selector: &str) -> Result<Vec<&Dataset>> {
        let selected: Vec<_> = self
            .0
            .iter()
            .filter(|d| {
                selector == "all"
                    || (selector == "native" && d.native.is_some())
                    || (selector == "kaggle" && d.download.competition.is_some())
                    || d.phase.eq_ignore_ascii_case(selector)
                    || d.info.id == selector
            })
            .collect();
        ensure!(
            !selected.is_empty(),
            "unknown selection '{selector}'; see atlas list"
        );
        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_covers_the_handover() -> Result<()> {
        let catalog = Catalog::load()?;
        assert_eq!(catalog.datasets().len(), 50);
        assert_eq!(catalog.select("p1")?.len(), 10);
        assert_eq!(catalog.select("native")?.len(), 41);
        assert_eq!(
            catalog
                .select("kaggle")?
                .iter()
                .map(|d| d.download.rank)
                .collect::<Vec<_>>(),
            [10, 11, 12, 14, 16, 17, 22, 23]
        );
        assert_eq!(catalog.get("fashion")?.source()?.bytes(), 30_878_645);
        assert!(catalog.get("ames")?.source().is_err());
        assert!(catalog.get("../bike").is_err());
        Ok(())
    }

    #[test]
    fn prevents_path_and_url_confusion() {
        for path in ["", ".", "..", ".hidden", "/tmp", "a/b", "..\\x", "C:\\"] {
            assert!(!component(path));
        }
        for url in [
            "file:///tmp",
            "http://example.org",
            "https://user@example.org",
        ] {
            assert!(https(url).is_err());
        }
    }
}
