//! Validate the published text experiments without access to the documents.
use super::{checked_confusion, valid_hash};
use anyhow::{Context, Result, ensure};
use bench_atlas::benchmark;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

fn compare_predictions(run: &Value, reference: &Value) -> Result<()> {
    let matrices = serde_json::to_vec(&[&run["confusion"], &run["sensitivity"]["confusion"]])?;
    ensure!(
        valid_hash(&run["predictions_sha256"])
            && run["predictions_sha256"] == reference["predictions_sha256"]
            && reference["matrices_sha256"] == format!("{:x}", Sha256::digest(matrices))
            && run["correct"] == reference["correct"]
            && run["vocabulary"]["terms"] == reference["terms"],
        "ordered predictions, confusion matrices, vocabulary or correct count differ from scikit-learn"
    );
    for key in ["accuracy", "macro_f1"] {
        let actual = run[key].as_f64().context("missing held-out metric")?;
        let expected = reference[key]
            .as_f64()
            .context("missing comparison metric")?;
        ensure!(
            (actual - expected).abs() <= 1e-12,
            "mismatched scikit-learn {key}"
        );
    }
    Ok(())
}

fn check_report(
    run: &Value,
    profile: &Value,
    reference: &Value,
    supports: &mut Option<Vec<usize>>,
) -> Result<()> {
    let full = checked_confusion(&run["confusion"], profile)?;
    ensure!(
        run["rows"] == full.rows
            && run["correct"] == full.correct
            && run["macro_f1"] == full.macro_f1
            && run["accuracy"] == full.accuracy
            && run["classes"] == serde_json::to_value(&full.classes)?,
        "text metrics disagree with the full confusion matrix"
    );
    let subset = &run["sensitivity"];
    let matrix: Vec<Vec<usize>> = serde_json::from_value(subset["confusion"].clone())?;
    let summary = benchmark::summarize_confusion(&matrix)?;
    ensure!(
        matrix.len() == full.classes.len()
            && reference["sensitivity_rows"] == summary.rows
            && valid_hash(&subset["ids_sha256"])
            && subset["ids_sha256"] == reference["sensitivity_ids_sha256"]
            && subset["selection"] == reference["selection"]
            && subset["rows"] == summary.rows
            && subset["correct"] == summary.correct
            && subset["macro_f1"] == summary.macro_f1
            && subset["accuracy"] == summary.accuracy
            && matrix.iter().enumerate().all(|(i, row)| row
                .iter()
                .enumerate()
                .all(|(j, &n)| run["confusion"][i][j]
                    .as_u64()
                    .is_some_and(|all| all >= n as u64))),
        "sensitivity scores must use a subset of the original predictions"
    );
    let counts: Vec<_> = summary.classes.iter().map(|c| c.support).collect();
    ensure!(
        *supports.get_or_insert_with(|| counts.clone()) == counts,
        "different test subsets across text models"
    );
    Ok(())
}

fn check_dataset(profile: &Value, raw: &Value, scores: &Value, reference: &Value) -> Result<()> {
    let names = profile["class_names"]
        .as_object()
        .context("missing class dictionary")?;
    ensure!(
        profile["features"] == 1
            && profile["feature_types"]["text"] == 1
            && profile["missing_cells"] == 0
            && raw["archive_sha256"] == reference["archive_sha256"],
        "text source or schema mismatch"
    );
    for part in ["train", "test"] {
        let classes = raw["partitions"][part]["counts"]
            .as_object()
            .context("missing text classes")?;
        let prepared = &profile[part]["target"];
        ensure!(
            prepared["rows"] == reference[format!("{part}_rows")]
                && prepared["rows"] == raw["partitions"][part]["records"]
                && names.len() == classes.len()
                && classes.iter().enumerate().all(|(i, (name, count))| {
                    let code = (i + 1).to_string();
                    names.get(&code).is_some_and(|label| label == name)
                        && prepared["counts"][&code] == *count
                }),
            "text label map or partition changed: {part}"
        );
    }
    let news = profile["id"] == "news";
    let excluded = if news {
        &raw["after_cleaning"]["blank_test"]
    } else {
        &raw["content"]["overlap"]["test_records_matching_train"]
    };
    let n = scores["test_rows"]
        .as_u64()
        .context("missing text test count")?;
    let subset_rows = n
        .checked_sub(excluded.as_u64().context("missing text exclusions")?)
        .context("invalid text exclusion count")?;
    ensure!(
        reference["sensitivity_rows"] == subset_rows,
        "reference subset disagrees with inventory"
    );
    let primary = if news { "macro_f1" } else { "accuracy" };
    let models = scores["models"].as_array().context("missing text models")?;
    let matched = reference["models"]
        .as_array()
        .context("missing text comparisons")?;
    ensure!(
        models.len() == 3 && matched.len() == models.len() + usize::from(news),
        "incomplete text comparison"
    );
    let mut supports = None;
    for (i, m) in models.iter().enumerate() {
        let paired = &matched[i];
        ensure!(
            m["task"] == "text"
                && m["score"] == m[primary]
                && paired["model"] == m["model"]
                && paired["view"] == "primary"
                && m["unfiltered"].is_object() == (news && i == 2),
            "incorrect primary track"
        );
        check_report(m, profile, reference, &mut supports)?;
        compare_predictions(m, paired)?;
        if let Some(other) = m.get("unfiltered") {
            let unfiltered = &matched[models.len()];
            ensure!(
                unfiltered["view"] == "unfiltered" && unfiltered["model"] == m["model"],
                "incorrect metadata comparison"
            );
            check_report(other, profile, reference, &mut supports)?;
            compare_predictions(other, unfiltered)?;
            let a = m["correct"].as_u64().context("missing clean score")?;
            let b = other["correct"].as_u64().context("missing raw score")?;
            let only_a = other["correct_only_cleaned"]
                .as_u64()
                .context("missing clean-only count")?;
            let only_b = other["correct_only_unfiltered"]
                .as_u64()
                .context("missing raw-only count")?;
            ensure!(
                only_a <= a && only_b <= b && a - only_a == b - only_b && only_b <= n - a,
                "inconsistent paired predictions"
            );
        }
    }
    Ok(())
}

pub(super) fn audit(
    profiles: &BTreeMap<&str, &Value>,
    inventories: &BTreeMap<&str, &Value>,
    scores: &BTreeMap<&str, &Value>,
) -> Result<()> {
    let comparison: Value = serde_json::from_str(include_str!("../../docs/text-crosscheck.json"))?;
    let cases = comparison["results"]
        .as_array()
        .context("missing cross-checks")?;
    ensure!(
        comparison["engine"] == "scikit-learn"
            && comparison["version"] == "1.8.0"
            && cases.len() == 2,
        "wrong reference suite"
    );
    for id in ["news", "imdb"] {
        let case = cases
            .iter()
            .find(|r| r["id"] == id)
            .context("missing text cross-check")?;
        check_dataset(profiles[id], inventories[id], scores[id], case)
            .with_context(|| format!("checking text experiment: {id}"))?;
    }
    Ok(())
}
