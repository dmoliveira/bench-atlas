//! Source-level measurements and an optional comparison after text cleaning.
//! Nothing is extracted to disk. Partition names refer to the upstream release.
mod archive;
mod text;
mod vision;

use crate::Cache;
use anyhow::{Result, ensure};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{self, BufReader, Read};
pub use text::{CleaningAudit, clean_newsgroup};
pub(crate) use text::{blank, imdb_documents, news_documents};
pub(crate) use vision::digit_rows;

#[derive(Debug, Default, Serialize)]
pub struct Partition {
    pub records: usize,
    pub distinct_inputs: usize,
    /// Uncompressed record payloads, including original line endings or label
    /// bytes, excluding archive headers, directories and auxiliary files.
    pub payload_bytes: u64,
    pub counts: BTreeMap<String, usize>,
}

/// Exact inputs, ignoring labels. A repeated input may be assigned different labels.
#[derive(Debug, Deserialize, Serialize)]
pub struct ContentAudit {
    pub distinct_inputs: usize,
    pub extra_copies: usize,
    pub inputs_with_conflicting_labels: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlap: Option<Overlap>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Overlap {
    pub shared_train_test_inputs: usize,
    pub test_records_matching_train: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_records_matching_unlabelled: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_records_matching_both: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct Inventory {
    pub id: String,
    pub revision: String,
    pub archive_sha256: String,
    pub partitions: BTreeMap<&'static str, Partition>,
    pub measurements: BTreeMap<&'static str, u64>,
    pub content: ContentAudit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_cleaning: Option<CleaningAudit>,
}

#[derive(Default)]
struct Seen {
    train: bool,
    unlabelled: bool,
    test: usize,
    label: Option<Box<str>>,
    conflict: bool,
}

// Only aggregate counts survive an inventory. The content digests are never
// exported, and test-first TAR order must give the same results as train-first.
#[derive(Default)]
struct Scan {
    partitions: BTreeMap<&'static str, Partition>,
    measurements: BTreeMap<&'static str, u64>,
    index: HashMap<[u8; 32], Seen>,
}

fn digest(mut input: impl Read, bytes: u64) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    ensure!(
        io::copy(&mut input, &mut hash)? == bytes,
        "truncated document"
    );
    Ok(hash.finalize().into())
}

impl Scan {
    fn add(&mut self, part: &'static str, label: Option<&str>, bytes: u64, hash: [u8; 32]) {
        let partition = self.partitions.entry(part).or_default();
        partition.records += 1;
        partition.payload_bytes += bytes;
        let seen = self.index.entry(hash).or_default();
        match part {
            "train" => seen.train = true,
            "test" => seen.test += 1,
            "unlabelled" => seen.unlabelled = true,
            _ => {}
        }
        if let Some(label) = label {
            *partition.counts.entry(label.to_owned()).or_default() += 1;
            if let Some(first) = &seen.label {
                seen.conflict |= first.as_ref() != label;
            } else {
                seen.label = Some(label.into());
            }
        }
    }

    fn summarize(&mut self) -> ContentAudit {
        let distinct_inputs = self.index.len();
        let records: usize = self.partitions.values().map(|p| p.records).sum();
        for (&part, counts) in &mut self.partitions {
            counts.distinct_inputs = match part {
                "train" => self.index.values().filter(|v| v.train).count(),
                "test" => self.index.values().filter(|v| v.test > 0).count(),
                "unlabelled" => self.index.values().filter(|v| v.unlabelled).count(),
                _ => distinct_inputs,
            };
        }
        let overlap = self.partitions.contains_key("test").then(|| {
            let mut hits = Overlap::default();
            let mut unlabelled = 0;
            let mut both = 0;
            for entry in self.index.values().filter(|entry| entry.test > 0) {
                if entry.train {
                    hits.shared_train_test_inputs += 1;
                    hits.test_records_matching_train += entry.test;
                }
                if entry.unlabelled {
                    unlabelled += entry.test;
                    if entry.train {
                        both += entry.test;
                    }
                }
            }
            if self.partitions.contains_key("unlabelled") {
                hits.test_records_matching_unlabelled = Some(unlabelled);
                hits.test_records_matching_both = Some(both);
            }
            hits
        });
        ContentAudit {
            distinct_inputs,
            extra_copies: records - distinct_inputs,
            inputs_with_conflicting_labels: self
                .index
                .values()
                .filter(|entry| entry.conflict)
                .count(),
            overlap,
        }
    }

    fn check(&self, name: &str, rows: usize, labels: usize) -> Result<()> {
        let valid = self.partitions.get(name).is_some_and(|p| {
            p.records == rows
                && p.counts.len() == labels
                && p.payload_bytes > 0
                && (labels == 0 || p.counts.values().sum::<usize>() == rows)
        });
        ensure!(
            valid,
            "unexpected {name} partition; expected {rows} records and {labels} labels"
        );
        Ok(())
    }
}

pub fn supported(id: &str) -> bool {
    matches!(id, "news" | "imdb" | "cifar" | "digits")
}

impl Cache {
    /// Verify one pinned source locally and count records and classes in its original format.
    pub fn inventory(&self, id: &str) -> Result<Inventory> {
        ensure!(supported(id), "no source inventory for {id}");
        let receipt = self.verify(id)?;
        ensure!(
            receipt.files.len() == 1,
            "expected a single compressed source"
        );
        let file = &receipt.files[0];
        let mut result = Scan::default();
        let mut after_cleaning = None;
        let input = GzDecoder::new(BufReader::new(File::open(&file.path)?));
        match id {
            "news" => after_cleaning = Some(text::news(input, &mut result)?),
            "imdb" => text::imdb(input, &mut result)?,
            "cifar" => vision::cifar(input, &mut result)?,
            "digits" => vision::digits(input, &mut result)?,
            _ => unreachable!(),
        }
        Ok(Inventory {
            id: receipt.id,
            revision: receipt.revision,
            archive_sha256: file.sha256.clone(),
            content: result.summarize(),
            partitions: result.partitions,
            measurements: result.measurements,
            after_cleaning,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_duplicate_inputs_test_matches_and_label_conflicts() {
        let mut scan = Scan::default();
        scan.add("test", Some("a"), 1, [1; 32]);
        scan.add("test", Some("a"), 1, [1; 32]);
        scan.add("unlabelled", None, 1, [1; 32]);
        scan.add("train", Some("b"), 1, [1; 32]);
        scan.add("train", Some("a"), 1, [2; 32]);
        scan.add("unlabelled", None, 1, [2; 32]);
        let report = scan.summarize();
        assert_eq!(
            (
                report.distinct_inputs,
                report.extra_copies,
                report.inputs_with_conflicting_labels
            ),
            (2, 4, 1)
        );
        let overlap = report.overlap.unwrap();
        assert_eq!(overlap.shared_train_test_inputs, 1);
        assert_eq!(overlap.test_records_matching_train, 2);
        assert_eq!(overlap.test_records_matching_unlabelled, Some(2));
        assert_eq!(overlap.test_records_matching_both, Some(2));
        assert_eq!(scan.partitions["test"].distinct_inputs, 1);
        assert_eq!(scan.partitions["train"].distinct_inputs, 2);
    }
}
