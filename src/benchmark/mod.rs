//! Small, deterministic reference estimators on the same prepared folds.
//! Metrics describe model quality only. No timings, raw rows or predictions are exported.
mod classification;
mod ratings;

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
    Multiclass {
        accuracy: f64,
        classes: Vec<ClassScore>,
        /// Rows = true, columns = predicted, both in `classes` order.
        confusion: Vec<Vec<usize>>,
    },
    Recommendation {
        mae: f64,
        unseen_item_ratings: usize,
        training_items: usize,
    },
}

#[derive(Serialize, Debug)]
pub struct ClassScore {
    pub label: u8,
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
        metric,
        models,
    })
}

pub fn supported(id: &str) -> bool {
    matches!(id, "movies" | "har")
}
