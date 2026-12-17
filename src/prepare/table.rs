use super::split::Split;
use anyhow::{Context, Result, ensure};
use csv::{StringRecord, Writer};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Integer,
    Float,
    Category,
    /// An empty document is an observed string, not an unknown value.
    Text,
}

#[derive(Debug, Serialize)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    pub missing: usize,
}

/// Records share a single UTF-8 buffer, avoiding one heap allocation per pixel
/// or numeric cell. The original order is retained until split export.
pub(super) struct Table {
    pub fields: Vec<Field>,
    pub targets: Vec<f64>,
    pub windows: Option<[String; 2]>,
    /// Per-source group IDs are never predictors. Retain only for disjoint splits.
    pub groups: Option<Vec<u32>>,
    /// One-based text classification targets in training-label order.
    pub class_names: Vec<String>,
    /// In-memory comparator for the metadata ablation. Never written with the split.
    pub original_posts: Option<Vec<String>>,
    pub unit: &'static str,
    pub discrete: bool,
    response: usize,
    bytes: Writer<Vec<u8>>,
    offsets: Vec<usize>,
}

impl Table {
    pub fn new(
        header: impl IntoIterator<Item = impl Into<String>>,
        kind: Kind,
        discrete: bool,
        unit: &'static str,
    ) -> Result<Self> {
        Self::with_capacity(header, kind, discrete, unit, 0)
    }

    pub fn with_capacity(
        header: impl IntoIterator<Item = impl Into<String>>,
        kind: Kind,
        discrete: bool,
        unit: &'static str,
        estimated_bytes: usize,
    ) -> Result<Self> {
        let fields: Vec<_> = header
            .into_iter()
            .map(|name| Field {
                name: name.into(),
                kind,
                missing: 0,
            })
            .collect();
        let response = fields
            .iter()
            .position(|f| f.name == "target")
            .context("missing target column")?;
        let names: HashSet<_> = fields.iter().map(|f| &f.name).collect();
        ensure!(names.len() == fields.len(), "duplicate column name");
        let mut storage = Vec::new();
        storage.try_reserve_exact(estimated_bytes)?;
        let mut bytes = Writer::from_writer(storage);
        bytes.write_record(fields.iter().map(|f| &f.name))?;
        bytes.flush()?;
        let offsets = vec![bytes.get_ref().len()];
        Ok(Self {
            fields,
            targets: Vec::new(),
            windows: None,
            groups: None,
            class_names: Vec::new(),
            original_posts: None,
            unit,
            discrete,
            response,
            bytes,
            offsets,
        })
    }

    pub fn len(&self) -> usize {
        self.targets.len()
    }

    pub fn push(&mut self, record: &StringRecord) -> Result<()> {
        ensure!(
            record.len() == self.fields.len(),
            "unexpected row width at record {}",
            self.len()
        );
        let mut target = None;
        for (i, (field, value)) in self.fields.iter_mut().zip(record).enumerate() {
            if value.is_empty() && field.kind != Kind::Text {
                field.missing += 1;
                continue;
            }
            let number = match field.kind {
                Kind::Integer => value
                    .parse::<i64>()
                    .with_context(|| format!("non-integer in {}", field.name))?
                    as f64,
                Kind::Float => value
                    .parse::<f64>()
                    .with_context(|| format!("non-numeric {}", field.name))?,
                Kind::Category | Kind::Text => continue,
            };
            ensure!(number.is_finite(), "non-finite {}", field.name);
            if i == self.response {
                target = Some(number);
            }
        }
        let target = target.context("missing target")?;
        if self.discrete {
            ensure!(
                (0.0..=255.0).contains(&target) && target.fract() == 0.0,
                "invalid class"
            );
        }
        self.targets.push(target);
        self.bytes.write_record(record)?;
        self.bytes.flush()?;
        self.offsets.push(self.bytes.get_ref().len());
        Ok(())
    }

    pub fn stratify(&self) -> Result<Split> {
        ensure!(self.discrete, "expected class labels");
        let labels = self.targets.iter().map(|&x| x as u8).collect::<Vec<_>>();
        Split::stratified(&labels)
    }

    pub fn header(&self) -> &[u8] {
        &self.bytes.get_ref()[..self.offsets[0]]
    }

    pub fn row(&self, index: usize) -> &[u8] {
        &self.bytes.get_ref()[self.offsets[index]..self.offsets[index + 1]]
    }

    pub fn overlaps(&self, split: &Split) -> (usize, usize) {
        let mut seen = HashSet::with_capacity(self.len());
        seen.extend(split.train.iter().map(|&i| self.row(i)));
        let cross = split
            .test
            .iter()
            .filter(|&&i| seen.contains(self.row(i)))
            .count();
        seen.extend(split.test.iter().map(|&i| self.row(i)));
        (self.len() - seen.len(), cross)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_test_rows_are_counted_individually_against_train() -> Result<()> {
        let mut t = Table::new(["x", "target"], Kind::Float, false, "units")?;
        for row in [["1", "2"], ["1", "3"], ["1", "2"], ["1", "2"], ["4", "3"]] {
            t.push(&StringRecord::from(row.to_vec()))?;
        }
        assert_eq!(t.overlaps(&Split::official(5, 2, "fixture")?), (2, 2));
        assert!(t.push(&StringRecord::from(vec!["1", ""])).is_err());
        assert!(t.push(&StringRecord::from(vec!["NaN", "1"])).is_err());
        Ok(())
    }
}
