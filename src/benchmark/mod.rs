//! Small, deterministic reference estimators on the same prepared folds.
//! Metrics describe model quality only. No timings, raw rows or predictions are exported.
mod classification;
mod ratings;
mod snapshot;
mod text;

pub use classification::{ConfusionSummary, summarize_confusion};
pub use snapshot::check_snapshot;
pub use text::{MetadataComparison, TextReport, TextSubset, Vocabulary};

use crate::prepare::Prepared;
use anyhow::{Result, bail};
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct Scores {
    pub id: String,
    pub revision: String,
    pub engine: &'static str,
    pub version: &'static str,
    pub platform: String,
    pub train_rows: usize,
    pub test_rows: usize,
    pub train_csv_sha256: String,
    pub test_csv_sha256: String,
    pub train_ids_sha256: String,
    pub test_ids_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train_groups_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_groups_sha256: Option<String>,
    pub metric: &'static str,
    pub models: Vec<Measurement>,
}

#[derive(Serialize, Debug)]
pub struct Measurement {
    pub model: &'static str,
    pub score: f64,
    #[serde(flatten)]
    pub details: Details,
}

#[derive(Serialize, Debug)]
#[serde(tag = "task", rename_all = "snake_case")]
pub enum Details {
    Text {
        #[serde(flatten)]
        report: Box<TextReport>,
        /// Same Newsgroups document IDs, with original message metadata retained.
        #[serde(skip_serializing_if = "Option::is_none")]
        unfiltered: Option<Box<MetadataComparison>>,
    },
    Multiclass {
        accuracy: f64,
        classes: Vec<ClassScore>,
        /// Rows = true, columns = predicted, both in `classes` order.
        confusion: Vec<Vec<usize>>,
        participant_macro_f1: GroupScores,
    },
    Recommendation {
        mae: f64,
        unseen_item_ratings: usize,
        training_items: usize,
    },
}

/// Descriptive variation across held-out participants, with equal weight per person.
#[derive(Serialize, Debug)]
pub struct GroupScores {
    pub count: usize,
    pub min: f64,
    pub mean: f64,
    pub max: f64,
}

#[derive(Serialize, Debug)]
pub struct ClassScore {
    pub label: usize,
    pub support: usize,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
}

/// Run all preset models for an identifier. No tuning on held-out labels.
pub fn run(prepared: &Prepared) -> Result<Scores> {
    let p = prepared.profile();
    let (metric, models) = match p.id.as_str() {
        "movies" => (
            "RMSE",
            ratings::run(prepared.train_csv(), prepared.test_csv())?,
        ),
        "har" => ("Macro-F1", classification::run(prepared)?),
        "news" | "imdb" => text::run(prepared)?,
        other => bail!("no native benchmark for {other}"),
    };
    Ok(Scores {
        id: p.id.clone(),
        revision: p.revision.clone(),
        engine: "bench-atlas/rust",
        version: env!("CARGO_PKG_VERSION"),
        platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        train_rows: p.train.target.rows,
        test_rows: p.test.target.rows,
        train_csv_sha256: p.train.csv_sha256.clone(),
        test_csv_sha256: p.test.csv_sha256.clone(),
        train_ids_sha256: p.train.ids_sha256.clone(),
        test_ids_sha256: p.test.ids_sha256.clone(),
        train_groups_sha256: p.train.groups_sha256.clone(),
        test_groups_sha256: p.test.groups_sha256.clone(),
        metric,
        models,
    })
}

pub fn supported(id: &str) -> bool {
    matches!(id, "movies" | "har" | "news" | "imdb")
}
