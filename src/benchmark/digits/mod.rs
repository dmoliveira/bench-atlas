//! Full-set clustering of the 1,797 Digits images. Only aggregate diagnostics
//! and permutation-invariant partition hashes leave the experiment.
mod kmeans;

use crate::{Cache, inventory};
use anyhow::{Context, Result, ensure};
use flate2::read::GzDecoder;
use kmeans::{FEATURES, Init, K, LIMIT, RESTARTS, TOL};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::BufReader;

const SEEDS: usize = 30;
const METHODS: [(&str, Init); 2] = [("k-means++", Init::PlusPlus), ("random", Init::Random)];

#[derive(Debug, Serialize, Deserialize)]
pub struct Study {
    pub id: String,
    pub engine: String,
    pub platform: String,
    pub version: String,
    pub revision: String,
    pub archive_sha256: String,
    pub pixels_sha256: String,
    pub labels_sha256: String,
    pub rows: usize,
    pub features: usize,
    pub constant_columns: Vec<usize>,
    pub clusters: usize,
    pub seeds: usize,
    pub restarts: usize,
    pub algorithm: String,
    pub max_iter: usize,
    pub tol: f64,
    pub metric: String,
    pub models: [Model; 2],
    pub paired: Paired,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub model: String,
    /// Mean adjusted Rand index after selecting by inertia within each seed.
    pub score: f64,
    pub population_sd: f64,
    pub mean_inertia: f64,
    pub first_mean_ari: f64,
    pub first_mean_inertia: f64,
    pub improved_over_first: usize,
    pub worse_than_first: usize,
    pub runs: Vec<Seed>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Seed {
    pub seed: u32,
    /// One-based position of the first minimum-inertia fit.
    pub winner: usize,
    pub restarts: [Restart; RESTARTS],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Restart {
    pub inertia: f64,
    pub iterations: usize,
    pub ari: f64,
    pub cluster_ids_sha256: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Paired {
    /// Differences use k-means++ minus random at the same seed.
    pub mean_ari_difference: f64,
    pub population_sd: f64,
    pub plus_plus_higher_ari: usize,
    pub random_higher_ari: usize,
    pub plus_plus_lower_inertia: usize,
    pub random_lower_inertia: usize,
    pub opposite_rankings: usize,
}

// Renumber by first appearance, so changing only the arbitrary cluster
// names cannot change a partition hash.
fn partition_hash(ids: &[u8]) -> String {
    let mut names = [u8::MAX; K];
    let mut next = 0;
    let mut hash = Sha256::new();
    for &id in ids {
        let name = &mut names[id as usize];
        if *name == u8::MAX {
            *name = next;
            next += 1;
        }
        hash.update([*name]);
    }
    format!("{:x}", hash.finalize())
}

fn ari(labels: &[u8], ids: &[u8]) -> f64 {
    let mut joint = [[0_usize; K]; K];
    let mut actual = [0; K];
    let mut fitted = [0; K];
    for (&label, &id) in labels.iter().zip(ids) {
        joint[label as usize][id as usize] += 1;
        actual[label as usize] += 1;
        fitted[id as usize] += 1;
    }
    // Unordered pairs in the same group on both, either, or neither axis.
    let pairs = |n: usize| n * n.saturating_sub(1) / 2;
    let both: usize = joint.into_iter().flatten().map(pairs).sum();
    let a = actual.into_iter().map(pairs).sum::<usize>();
    let b = fitted.into_iter().map(pairs).sum::<usize>();
    let total = pairs(labels.len());
    if a == both && b == both {
        return 1.;
    }
    let expected = a as f64 * b as f64;
    (both as f64 * total as f64 - expected) / ((a + b) as f64 * total as f64 * 0.5 - expected)
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    values.sum::<f64>() / SEEDS as f64
}

fn moments(values: impl Iterator<Item = f64> + Clone) -> (f64, f64) {
    let avg = mean(values.clone());
    let variance = mean(values.map(|v| (v - avg).powi(2)));
    (avg, variance.sqrt())
}

impl Seed {
    fn selected(&self) -> &Restart {
        &self.restarts[self.winner - 1]
    }
}

impl Model {
    fn summarize(name: &str, runs: Vec<Seed>) -> Self {
        let (score, population_sd) = moments(runs.iter().map(|s| s.selected().ari));
        Self {
            model: name.into(),
            score,
            population_sd,
            mean_inertia: mean(runs.iter().map(|s| s.selected().inertia)),
            first_mean_ari: mean(runs.iter().map(|s| s.restarts[0].ari)),
            first_mean_inertia: mean(runs.iter().map(|s| s.restarts[0].inertia)),
            improved_over_first: runs
                .iter()
                .filter(|s| s.selected().ari > s.restarts[0].ari)
                .count(),
            worse_than_first: runs
                .iter()
                .filter(|s| s.selected().ari < s.restarts[0].ari)
                .count(),
            runs,
        }
    }
}

impl Paired {
    fn compare([plus, random]: &[Model; 2]) -> Self {
        let pairs = plus
            .runs
            .iter()
            .zip(&random.runs)
            .map(|(a, b)| (a.selected(), b.selected()));
        let (mean_ari_difference, population_sd) =
            moments(pairs.clone().map(|(a, b)| a.ari - b.ari));
        Self {
            mean_ari_difference,
            population_sd,
            plus_plus_higher_ari: pairs.clone().filter(|(a, b)| a.ari > b.ari).count(),
            random_higher_ari: pairs.clone().filter(|(a, b)| a.ari < b.ari).count(),
            plus_plus_lower_inertia: pairs.clone().filter(|(a, b)| a.inertia < b.inertia).count(),
            random_lower_inertia: pairs.clone().filter(|(a, b)| a.inertia > b.inertia).count(),
            opposite_rankings: pairs
                .filter(|(a, b)| (a.ari - b.ari) * (a.inertia - b.inertia) > 0.)
                .count(),
        }
    }
}

impl Study {
    /// Recompute summary statistics and enforce label-free restart selection
    /// when publishing a saved study, without loading the original images.
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.id == "digits"
                && self.rows == 1797
                && self.features == FEATURES
                && self.constant_columns == [0, 32, 39]
                && self.clusters == K
                && self.seeds == SEEDS
                && self.restarts == RESTARTS
                && self.max_iter == LIMIT
                && self.tol == TOL
                && self.algorithm == "lloyd"
                && self.metric == "ARI",
            "invalid Digits protocol"
        );
        for (m, (name, _)) in self.models.iter().zip(METHODS) {
            ensure!(m.runs.len() == SEEDS, "incomplete Digits seeds");
            for (seed, run) in m.runs.iter().enumerate() {
                let best = run
                    .restarts
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| a.inertia.total_cmp(&b.inertia))
                    .unwrap()
                    .0;
                ensure!(
                    run.seed as usize == seed
                        && run.winner == best + 1
                        && run.restarts.iter().all(|r| r.inertia > 0.
                            && (-0.5..=1.).contains(&r.ari)
                            && (1..=LIMIT).contains(&r.iterations)),
                    "invalid {name} seed {seed} or winner"
                );
            }
            let expected = Model::summarize(name, m.runs.clone());
            ensure!(m == &expected, "inconsistent {name} aggregate scores");
        }
        ensure!(
            self.paired == Paired::compare(&self.models),
            "inconsistent paired comparison"
        );
        Ok(())
    }
}

/// Fit both fixed initialisation tracks from the pinned CSV, in source order.
pub fn run(cache: &Cache) -> Result<Study> {
    let receipt = cache.verify("digits")?;
    let [source] = receipt.files.as_slice() else {
        anyhow::bail!("expected one Digits archive")
    };
    let input = GzDecoder::new(BufReader::new(File::open(&source.path)?));
    let mut x = Vec::new();
    let mut labels = Vec::new();
    let mut pixels_hash = Sha256::new();
    inventory::digit_rows(input, |pixels, label, _| {
        pixels_hash.update(pixels);
        x.push(pixels.map(f64::from));
        labels.push(label);
    })?;
    let constant_columns = kmeans::standardize(&mut x);
    let tolerance = TOL * (FEATURES - constant_columns.len()) as f64 / FEATURES as f64;
    let measure = |(name, init)| -> Result<Model> {
        let runs = (0..SEEDS as u32)
            .into_par_iter()
            .map(|seed| -> Result<Seed> {
                let (fits, winner) = kmeans::fit_seed(&x, init, seed, tolerance)
                    .with_context(|| format!("fitting {name} seed {seed}"))?;
                // The winner is locked before computing even the first ARI.
                let restarts = std::array::from_fn(|i| Restart {
                    inertia: fits[i].inertia,
                    iterations: fits[i].iterations,
                    ari: ari(&labels, &fits[i].ids),
                    cluster_ids_sha256: partition_hash(&fits[i].ids),
                });
                Ok(Seed {
                    seed,
                    winner: winner + 1,
                    restarts,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Model::summarize(name, runs))
    };
    let models = [measure(METHODS[0])?, measure(METHODS[1])?];
    Ok(Study {
        id: receipt.id,
        engine: "bench-atlas/rust".into(),
        platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        version: env!("CARGO_PKG_VERSION").into(),
        revision: receipt.revision,
        archive_sha256: source.sha256.clone(),
        pixels_sha256: format!("{:x}", pixels_hash.finalize()),
        labels_sha256: format!("{:x}", Sha256::digest(labels)),
        rows: x.len(),
        features: FEATURES,
        constant_columns,
        clusters: K,
        seeds: SEEDS,
        restarts: RESTARTS,
        algorithm: "lloyd".into(),
        max_iter: LIMIT,
        tol: TOL,
        metric: "ARI".into(),
        paired: Paired::compare(&models),
        models,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ari_and_digest_ignore_cluster_names_but_detect_different_groupings() {
        let labels = [0, 0, 1, 1];
        let renamed = [9, 9, 2, 2];
        let crossed = [9, 2, 9, 2];
        assert_eq!(ari(&labels, &renamed), 1.);
        assert_eq!(ari(&labels, &crossed), -0.5);
        assert_eq!(ari(&[1, 1, 1], &[3, 3, 3]), 1.);
        assert_eq!(partition_hash(&labels), partition_hash(&renamed));
        assert_ne!(partition_hash(&labels), partition_hash(&crossed));
    }
}
