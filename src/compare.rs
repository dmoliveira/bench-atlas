use anyhow::{Context, Result, ensure};
use bench_atlas::{Catalog, ReferenceRun};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::path::Path;

#[derive(Serialize)]
struct Comparison<'a> {
    reference: &'a ReferenceRun,
    observed: ReferenceRun,
    delta: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    train_csv_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    test_csv_sha256: Option<String>,
}

fn digest(path: &Path) -> Result<Option<String>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    let mut hash = Sha256::new();
    std::io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(Some(format!("{:x}", hash.finalize())))
}

fn compare<'a>(reference: &'a ReferenceRun, root: &Path) -> Result<Comparison<'a>> {
    let dir = root.join(&reference.id);
    let result = dir.join("result.json");
    let observed: ReferenceRun = serde_json::from_reader(
        File::open(&result).with_context(|| format!("open {}", result.display()))?,
    )?;
    ensure!(
        reference.id == observed.id
            && reference.model == observed.model
            && reference.metric == observed.metric
            && reference.sklearn == observed.sklearn
            && reference.train == observed.train
            && reference.test == observed.test
            && reference.features == observed.features
            && reference.missing == observed.missing,
        "{}: incompatible dataset, model, library version, metric or dimensions",
        reference.id
    );
    Ok(Comparison {
        reference,
        delta: observed.score - reference.score,
        observed,
        train_csv_sha256: digest(&dir.join("train.csv"))?,
        test_csv_sha256: digest(&dir.join("test.csv"))?,
    })
}

pub fn run(selection: &str, root: &Path, json: bool, exact: bool) -> Result<()> {
    let catalog = Catalog::load()?;
    let rows: Vec<_> = catalog
        .select(selection)?
        .into_iter()
        .filter_map(|d| d.result.as_ref())
        .map(|baseline| compare(baseline, root))
        .collect::<Result<_>>()?;
    ensure!(!rows.is_empty(), "no reference run for {selection}");
    let matches = rows.iter().filter(|r| r.delta == 0.).count();
    if json {
        println!("{}", serde_json::to_string_pretty(&rows)?);
    } else {
        println!("Dataset      Metric         Reference       Observed       Δ score");
        for row in &rows {
            println!(
                "{:12} {:10} {:14.7} {:14.7} {:+13.7}",
                row.observed.id,
                row.observed.metric,
                row.reference.score,
                row.observed.score,
                row.delta
            );
        }
        println!(
            "{matches}/{} identical scores. Δ = observed − reference. Check split identities before attributing differences.",
            rows.len()
        );
    }
    ensure!(
        !exact || matches == rows.len(),
        "score differences detected"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_incomparable_runs_even_if_scores_match() -> Result<()> {
        let catalog = Catalog::load()?;
        let baseline = catalog.get("cancer")?.result.as_ref().unwrap();
        let mut observed = serde_json::to_value(baseline)?;
        observed["train"] = 456.into();
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("cancer");
        std::fs::create_dir(&dir)?;
        std::fs::write(dir.join("result.json"), serde_json::to_vec(&observed)?)?;
        assert!(compare(baseline, temp.path()).is_err());
        Ok(())
    }
}
