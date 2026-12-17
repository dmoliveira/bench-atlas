//! Native table preparation. Source rows remain local. Only aggregate
//! summaries and hashes of ordered splits belong in the public guide.
use crate::archive;
mod har;
mod p1;
mod split;
mod table;
mod text;

use crate::{Cache, Dataset, Receipt};
use anyhow::{Context, Result, ensure};
use csv::StringRecord;
use serde::Serialize;
use sha2::{Digest, Sha256};
use split::Split;
pub(crate) use split::shuffle;
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use table::Table;
pub use table::{Field, Kind};

#[derive(Debug, Serialize)]
pub struct Summary {
    pub rows: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub standard_deviation: f64,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<u8, usize>,
}

#[derive(Debug, Serialize)]
pub struct Partition {
    pub target: Summary,
    pub window: Option<String>,
    pub csv_bytes: u64,
    pub csv_sha256: String,
    pub ids_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups_sha256: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GroupAudit {
    pub train: usize,
    pub test: usize,
    pub shared: usize,
}

#[derive(Debug, Serialize)]
pub struct Profile {
    pub id: String,
    pub revision: String,
    pub source: String,
    pub provider: String,
    pub terms: String,
    pub inputs: Vec<Input>,
    pub split: &'static str,
    pub seed: Option<u32>,
    pub rows: usize,
    pub features: usize,
    pub feature_types: BTreeMap<&'static str, usize>,
    pub missing_cells: usize,
    pub missing_by_column: BTreeMap<String, usize>,
    pub repeated_rows: usize,
    pub shared_row_ids: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<GroupAudit>,
    pub test_rows_matching_training: usize,
    pub target_unit: &'static str,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub class_names: BTreeMap<u8, String>,
    pub train: Partition,
    pub test: Partition,
}

#[derive(Debug, Serialize)]
pub struct Input {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
    pub retrieved_at: Option<String>,
}

/// An in-memory dataset with validated, disjoint partitions, prepared offline.
/// Use `save` for local training files and `profile` to inspect aggregate counts.
pub struct Prepared {
    table: Table,
    split: Split,
    profile: Profile,
}

struct CsvStream<'a> {
    table: &'a Table,
    remaining: std::slice::Iter<'a, usize>,
    current: &'a [u8],
}

impl Read for CsvStream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.current.is_empty() {
            let Some(&id) = self.remaining.next() else {
                return Ok(0);
            };
            self.current = self.table.row(id);
        }
        self.current.read(buf)
    }
}

impl Cache {
    /// Verify the pinned local files, then parse and partition them without network access.
    pub fn prepare(&self, id: &str) -> Result<Prepared> {
        let d = self.catalog().get(id)?;
        ensure!(
            supported(d),
            "native preparation unavailable for {id}; see atlas inspect {id}"
        );
        let receipt = self.verify(id)?;
        let (table, split) = match id {
            "har" => har::load(&receipt),
            "news" | "imdb" => text::load(&receipt),
            _ => p1::load(&receipt),
        }
        .with_context(|| format!("parsing {id}"))?;
        Prepared::new(d, receipt, table, split)
    }

    pub fn prepared_path(&self, id: &str) -> Result<PathBuf> {
        let plan = self.plan(id)?;
        Ok(self
            .root
            .join("prepared")
            .join(id)
            .join(&plan.source.revision))
    }
}

pub fn supported(dataset: &Dataset) -> bool {
    matches!(
        dataset.info.id.as_str(),
        "cancer"
            | "housing"
            | "concrete"
            | "bank"
            | "cover"
            | "fraud"
            | "fashion"
            | "movies"
            | "bike"
            | "har"
            | "news"
            | "imdb"
    )
}

fn summarize(t: &Table, ids: &[usize], part: usize) -> Partition {
    let mut target = Summary {
        rows: ids.len(),
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        mean: 0.,
        standard_deviation: 0.,
        counts: BTreeMap::new(),
    };
    let mut m2 = 0.;
    let mut csv = Sha256::new();
    csv.update(t.header());
    let mut size = t.header().len();
    let mut index = Sha256::new();
    let mut group_hash = t.groups.as_ref().map(|_| Sha256::new());
    for (i, &id) in ids.iter().enumerate() {
        let value = t.targets[id];
        target.min = target.min.min(value);
        target.max = target.max.max(value);
        let delta = value - target.mean;
        target.mean += delta / (i + 1) as f64;
        m2 += delta * (value - target.mean);
        if t.discrete {
            *target.counts.entry(value as u8).or_default() += 1;
        }
        size += t.row(id).len();
        csv.update(t.row(id));
        writeln!(index, "{id}").expect("digest writes are infallible");
        if let (Some(hash), Some(groups)) = (&mut group_hash, &t.groups) {
            writeln!(hash, "{}", groups[id]).expect("digest writes are infallible");
        }
    }
    target.standard_deviation = (m2 / ids.len() as f64).sqrt();
    Partition {
        target,
        window: t.windows.as_ref().map(|w| w[part].clone()),
        csv_bytes: size as u64,
        csv_sha256: format!("{:x}", csv.finalize()),
        ids_sha256: format!("{:x}", index.finalize()),
        groups_sha256: group_hash.map(|h| format!("{:x}", h.finalize())),
    }
}

fn check_groups(groups: &[u32], split: &Split) -> Result<GroupAudit> {
    ensure!(
        groups.len() == split.train.len() + split.test.len(),
        "group IDs do not align with rows"
    );
    let unique = |rows: &[usize]| rows.iter().map(|&i| groups[i]).collect::<HashSet<_>>();
    let train = unique(&split.train);
    let test = unique(&split.test);
    let shared = train.intersection(&test).count();
    ensure!(shared == 0, "{shared} groups cross the train/test boundary");
    Ok(GroupAudit {
        train: train.len(),
        test: test.len(),
        shared,
    })
}

impl Prepared {
    fn new(d: &Dataset, receipt: Receipt, table: Table, split: Split) -> Result<Self> {
        split.validate(table.len())?;
        let groups = table
            .groups
            .as_deref()
            .map(|g| check_groups(g, &split))
            .transpose()?;
        let (repeated_rows, test_rows_matching_training) = table.overlaps(&split);
        let mut feature_types = BTreeMap::new();
        let mut missing_by_column = BTreeMap::new();
        for f in &table.fields {
            if f.name != "target" {
                let kind = match f.kind {
                    Kind::Float => "float",
                    Kind::Integer => "integer",
                    Kind::Category => "category",
                    Kind::Text => "text",
                };
                *feature_types.entry(kind).or_default() += 1;
            }
            if f.missing > 0 {
                missing_by_column.insert(f.name.clone(), f.missing);
            }
        }
        let profile = Profile {
            id: receipt.id,
            revision: receipt.revision,
            source: d.info.source.clone(),
            provider: receipt.provider,
            terms: receipt.terms,
            inputs: receipt
                .files
                .into_iter()
                .map(|f| Input {
                    url: f.url,
                    bytes: f.bytes,
                    sha256: f.sha256,
                    retrieved_at: f.retrieved_at,
                })
                .collect(),
            split: split.method,
            seed: split.seed,
            rows: table.len(),
            features: table.fields.len() - 1,
            feature_types,
            missing_cells: table.fields.iter().map(|c| c.missing).sum(),
            missing_by_column,
            repeated_rows,
            shared_row_ids: 0,
            groups,
            test_rows_matching_training,
            target_unit: table.unit,
            class_names: table
                .class_names
                .iter()
                .enumerate()
                .map(|(i, name)| ((i + 1) as u8, name.clone()))
                .collect(),
            train: summarize(&table, &split.train, 0),
            test: summarize(&table, &split.test, 1),
        };
        if let Some(r) = &d.result {
            ensure!(
                (r.train, r.test, r.features, r.missing)
                    == (
                        split.train.len(),
                        split.test.len(),
                        profile.features,
                        profile.missing_cells
                    ),
                "dimensions or nulls disagree with reference for {}",
                d.info.id
            );
        }
        if let Some(counts) = d
            .download
            .extra
            .get("dist")
            .and_then(|v| v.as_object())
            .filter(|_| table.discrete)
        {
            let mut observed = profile.train.target.counts.clone();
            for (&class, &n) in &profile.test.target.counts {
                *observed.entry(class).or_default() += n;
            }
            ensure!(
                observed.len() == counts.len()
                    && observed.iter().all(|(k, &n)| counts
                        .get(&k.to_string())
                        .and_then(|v| v.as_u64())
                        == Some(n as u64)),
                "class distribution disagrees with reference"
            );
        }
        Ok(Self {
            table,
            split,
            profile,
        })
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn schema(&self) -> &[Field] {
        &self.table.fields
    }

    /// Ordered, zero-based positions in the source. For official split files
    /// the training file comes first, followed by the test file.
    pub fn indices(&self) -> (&[usize], &[usize]) {
        (&self.split.train, &self.split.test)
    }

    /// Optional local group IDs in source order. Index with `indices()` when
    /// forming participant-disjoint validation folds within training.
    pub fn groups(&self) -> Option<&[u32]> {
        self.table.groups.as_deref()
    }

    pub(crate) fn original_posts(&self) -> Option<&[String]> {
        self.table.original_posts.as_deref()
    }

    fn stream<'a>(&'a self, ids: &'a [usize]) -> CsvStream<'a> {
        CsvStream {
            table: &self.table,
            remaining: ids.iter(),
            current: self.table.header(),
        }
    }

    /// Stream the prepared training CSV, including its header, without writing to disk.
    pub fn train_csv(&self) -> impl Read + '_ {
        self.stream(&self.split.train)
    }

    /// Stream the held-out CSV, including its header.
    pub fn test_csv(&self) -> impl Read + '_ {
        self.stream(&self.split.test)
    }

    fn partitions(&self) -> [(&str, &[usize], &Partition); 2] {
        [
            ("train", &self.split.train, &self.profile.train),
            ("test", &self.split.test, &self.profile.test),
        ]
    }

    /// Check a saved export against this preparation without creating or replacing files.
    pub fn verify_saved(&self, destination: impl AsRef<Path>) -> Result<()> {
        let dest = destination.as_ref();
        for (name, _, stats) in self.partitions() {
            for (ext, expected) in [("csv", &stats.csv_sha256), ("ids", &stats.ids_sha256)] {
                let path = dest.join(format!("{name}.{ext}"));
                ensure!(
                    digest(&path)? == *expected,
                    "modified split: {}",
                    path.display()
                );
            }
            if let Some(expected) = &stats.groups_sha256 {
                ensure!(
                    digest(&dest.join(format!("{name}.groups")))? == *expected,
                    "modified {name} group IDs"
                );
            }
        }
        let saved: serde_json::Value =
            serde_json::from_reader(File::open(dest.join("schema.json"))?)?;
        ensure!(
            saved == serde_json::to_value(self.schema())?,
            "modified schema"
        );
        if !self.profile.class_names.is_empty() {
            let labels: BTreeMap<u8, String> =
                serde_json::from_reader(File::open(dest.join("labels.json"))?)?;
            ensure!(
                labels == self.profile.class_names,
                "modified label dictionary"
            );
        }
        Ok(())
    }

    /// Export CSV and row IDs together. Repeated calls verify an existing
    /// export rather than silently replacing modified training data.
    pub fn save(&self, destination: impl AsRef<Path>) -> Result<()> {
        let dest = destination.as_ref();
        if dest.try_exists()? {
            return self.verify_saved(dest);
        }
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let required = self.profile.train.csv_bytes
            + self.profile.test.csv_bytes
            + self.profile.rows as u64 * 24;
        ensure!(
            fs2::available_space(parent)?.saturating_sub(256 * 1024 * 1024) >= required,
            "insufficient space for prepared data"
        );
        let temp = tempfile::tempdir_in(parent)?;
        for (name, rows, _) in self.partitions() {
            let mut csv = BufWriter::new(File::create(temp.path().join(format!("{name}.csv")))?);
            let mut ids = BufWriter::new(File::create(temp.path().join(format!("{name}.ids")))?);
            csv.write_all(self.table.header())?;
            for &i in rows {
                csv.write_all(self.table.row(i))?;
                writeln!(ids, "{i}")?;
            }
            csv.flush()?;
            ids.flush()?;
            if let Some(groups) = &self.table.groups {
                let mut output =
                    BufWriter::new(File::create(temp.path().join(format!("{name}.groups")))?);
                for &i in rows {
                    writeln!(output, "{}", groups[i])?;
                }
                output.flush()?;
            }
        }
        fs::write(
            temp.path().join("schema.json"),
            serde_json::to_vec_pretty(self.schema())?,
        )?;
        if !self.profile.class_names.is_empty() {
            fs::write(
                temp.path().join("labels.json"),
                serde_json::to_vec_pretty(&self.profile.class_names)?,
            )?;
        }
        fs::rename(temp.path(), dest)?;
        Ok(())
    }

    /// Compare each field in order, using the schema to distinguish categorical
    /// values from real numbers. Reads reference files without modifying them.
    pub fn compare_csv(&self, reference_dir: impl AsRef<Path>) -> Result<Parity> {
        let mut comparison = Parity::default();
        for (name, ids, _) in self.partitions() {
            let path = reference_dir.as_ref().join(format!("{name}.csv"));
            let mut reference = csv::Reader::from_path(&path)?;
            ensure!(
                reference
                    .headers()?
                    .iter()
                    .eq(self.schema().iter().map(|f| f.name.as_str())),
                "header mismatch: {}",
                path.display()
            );
            let mut row = StringRecord::new();
            let mut expected = StringRecord::new();
            let mut input = csv::Reader::from_reader(self.stream(ids));
            for ordinal in 0..ids.len() {
                ensure!(
                    reference.read_record(&mut expected)?,
                    "short reference: {name}"
                );
                ensure!(input.read_record(&mut row)?, "empty native row");
                for (i, field) in self.schema().iter().enumerate() {
                    comparison.cells += 1;
                    if row[i] == expected[i] {
                        continue;
                    }
                    let matches = match field.kind {
                        Kind::Float if !row[i].is_empty() && !expected[i].is_empty() => {
                            let a = row[i].parse::<f64>()?;
                            let b = expected[i].parse::<f64>()?;
                            let delta = (a - b).abs();
                            comparison.max_abs_difference =
                                comparison.max_abs_difference.max(delta);
                            if delta > 0. {
                                comparison.float_rounding += 1;
                            }
                            a.is_finite() && b.is_finite() && delta <= 1e-12 * (1. + b.abs())
                        }
                        _ => false,
                    };
                    ensure!(
                        matches,
                        "{name} row {ordinal}, column {} differs from reference",
                        field.name
                    );
                }
            }
            ensure!(
                !reference.read_record(&mut expected)?,
                "extra reference rows: {name}"
            );
            comparison
                .reference_csv_sha256
                .insert(name.to_owned(), digest(&path)?);
        }
        Ok(comparison)
    }
}

fn digest(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(
        &mut File::open(path).with_context(|| format!("open {}", path.display()))?,
        &mut hash,
    )?;
    Ok(format!("{:x}", hash.finalize()))
}

#[derive(Default, Debug, Serialize)]
pub struct Parity {
    pub cells: usize,
    pub float_rounding: usize,
    pub max_abs_difference: f64,
    pub reference_csv_sha256: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Catalog;

    fn fixture() -> Result<Prepared> {
        let mut t = Table::new(["value", "category", "target"], Kind::Float, false, "test")?;
        t.fields[1].kind = Kind::Category;
        for row in [["1.0", "a", "1"], ["", "a,b", "2"], ["2.5", "unseen", "3"]] {
            t.push(&StringRecord::from(row.to_vec()))?;
        }
        let catalog = Catalog::load()?;
        let d = catalog.get("ames")?;
        let r = Receipt {
            id: "fixture".into(),
            revision: "test".into(),
            provider: "local".into(),
            terms: "fixture".into(),
            files: vec![],
        };
        Prepared::new(d, r, t, Split::official(3, 2, "fixture")?)
    }

    #[test]
    fn exports_ordered_rows_and_refuses_modified_splits() -> Result<()> {
        let dataset = fixture()?;
        let root = tempfile::tempdir()?;
        let path = root.path().join("splits");
        assert!(dataset.verify_saved(&path).is_err());
        assert!(!path.exists());
        dataset.save(&path)?;
        dataset.save(&path)?;
        dataset.verify_saved(&path)?;
        assert_eq!(fs::read_to_string(path.join("train.ids"))?, "0\n1\n");
        assert_eq!(fs::read_to_string(path.join("test.ids"))?, "2\n");
        assert_eq!(dataset.profile().missing_by_column["value"], 1);
        assert_eq!(dataset.profile().train.target.mean, 1.5);
        assert_eq!(dataset.profile().train.target.standard_deviation, 0.5);
        assert_eq!(dataset.compare_csv(&path)?.cells, 9);
        fs::write(path.join("test.ids"), "0\n")?;
        assert!(dataset.verify_saved(&path).is_err());
        assert!(dataset.save(&path).is_err());
        assert_eq!(fs::read_to_string(path.join("test.ids"))?, "0\n");
        Ok(())
    }

    #[test]
    fn parity_tolerates_real_rounding_but_not_missing_or_category_changes() -> Result<()> {
        let dataset = fixture()?;
        let root = tempfile::tempdir()?;
        let path = root.path().join("reference");
        dataset.save(&path)?;
        let reference = path.join("test.csv");
        fs::write(
            &reference,
            "value,category,target\n2.500000000000001,unseen,3\n",
        )?;
        assert_eq!(dataset.compare_csv(&path)?.float_rounding, 1);
        for row in [
            "2.51,unseen,3",
            "2.5,other,3",
            ",unseen,3",
            "2.5,unseen,3\n2.5,unseen,3",
        ] {
            fs::write(&reference, format!("value,category,target\n{row}\n"))?;
            assert!(dataset.compare_csv(&path).is_err());
        }
        Ok(())
    }

    #[test]
    fn disjoint_ordinals_are_not_enough_for_grouped_data() -> Result<()> {
        let split = Split::official(5, 3, "participants")?;
        assert!(check_groups(&[1, 1, 2, 3, 1], &split).is_err());
        assert!(check_groups(&[1, 1, 2, 3], &split).is_err());
        let counts = check_groups(&[1, 1, 2, 3, 3], &split)?;
        assert_eq!((counts.train, counts.test, counts.shared), (2, 1, 0));
        Ok(())
    }
}
