//! Compare full-set clustering against independent scikit-learn fits, including
//! the three restarts per seed that weren't selected for the primary score.
use super::valid_hash;
use anyhow::{Context, Result, ensure};
use bench_atlas::benchmark::digits::Study;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    init: String,
    runs: Vec<Seed>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Seed {
    seed: u32,
    winner: usize,
    partitions_sha256: String,
    iterations: [usize; 4],
    ari: [f64; 4],
    inertia: [f64; 4],
}

pub(super) fn audit(run: &Value, inventory: &Value) -> Result<()> {
    let reference: Value = serde_json::from_str(include_str!("../../docs/digits-crosscheck.json"))?;
    let study: Study = serde_json::from_value(run.clone())?;
    study.validate()?;
    ensure!(
        reference["engine"] == "scikit-learn"
            && reference["version"] == "1.8.0"
            && reference["numpy"] == "2.3.5"
            && inventory["archive_sha256"] == study.archive_sha256
            && inventory["partitions"]["all"]["records"] == study.rows
            && valid_hash(&run["pixels_sha256"])
            && valid_hash(&run["labels_sha256"])
            && run.get("train_rows").is_none()
            && run.get("test_rows").is_none(),
        "invalid Digits source or full-set evaluation"
    );
    for field in [
        "archive_sha256",
        "pixels_sha256",
        "labels_sha256",
        "rows",
        "features",
        "constant_columns",
        "clusters",
        "seeds",
        "restarts",
        "algorithm",
        "max_iter",
        "tol",
    ] {
        ensure!(
            run[field] == reference[field],
            "Digits cross-check differs: {field}"
        );
    }
    let results: [Reference; 2] = serde_json::from_value(reference["results"].clone())?;
    for (model, expected) in study.models.iter().zip(results) {
        ensure!(
            model.model == expected.init && expected.runs.len() == study.seeds,
            "incomplete Digits reference"
        );
        for (run, matched) in model.runs.iter().zip(expected.runs) {
            let mut partitions = Sha256::new();
            ensure!(
                run.seed == matched.seed && run.winner == matched.winner,
                "Digits seed or winning restart differs"
            );
            for (j, fit) in run.restarts.iter().enumerate() {
                ensure!(
                    fit.iterations == matched.iterations[j]
                        && (fit.ari - matched.ari[j]).abs() <= 1e-12
                        && (fit.inertia - matched.inertia[j]).abs() <= 1e-7,
                    "Digits {} seed {} restart {} differs from scikit-learn",
                    model.model,
                    run.seed,
                    j + 1
                );
                let digest = &fit.cluster_ids_sha256;
                ensure!(
                    digest.len() == 64 && digest.is_ascii(),
                    "bad partition hash"
                );
                for offset in (0..64).step_by(2) {
                    partitions.update([u8::from_str_radix(&digest[offset..offset + 2], 16)
                        .context("bad partition digest")?]);
                }
            }
            ensure!(
                format!("{:x}", partitions.finalize()) == matched.partitions_sha256,
                "Digits {} seed {} assignments differ from scikit-learn",
                model.model,
                run.seed
            );
            ensure!(
                (0.40..=0.64).contains(&run.restarts[run.winner - 1].ari),
                "selected ARI outside the plotted range; update the Digits chart"
            );
        }
    }
    Ok(())
}
