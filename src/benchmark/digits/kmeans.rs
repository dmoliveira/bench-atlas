//! Lloyd's algorithm for the fixed Digits protocol. No labels enter this module.
use anyhow::{Result, ensure};
use rand_mt::Mt;

pub(super) const K: usize = 10;
pub(super) const FEATURES: usize = 64;
pub(super) const LIMIT: usize = 300;
pub(super) const TOL: f64 = 1e-4;
pub(super) const RESTARTS: usize = 4;
pub(super) type Point = [f64; FEATURES];
type Centers = [Point; K];

#[derive(Clone, Copy)]
pub(super) enum Init {
    PlusPlus,
    Random,
}

/// Full-population standardisation. Constant columns become zero and
/// contribute zero to the mean variance used to scale the stopping threshold.
pub(super) fn standardize(x: &mut [Point]) -> Vec<usize> {
    let mut constant = Vec::new();
    let n = x.len() as f64;
    for j in 0..FEATURES {
        let mean = x.iter().map(|row| row[j]).sum::<f64>() / n;
        let variance = x.iter().map(|row| (row[j] - mean).powi(2)).sum::<f64>() / n;
        let scale = if variance == 0. {
            constant.push(j);
            1.
        } else {
            variance.sqrt()
        };
        for row in &mut *x {
            row[j] = (row[j] - mean) / scale;
        }
    }
    constant
}

// NumPy RandomState's 53-bit float consumes two consecutive MT19937 words.
fn uniform(rng: &mut Mt) -> f64 {
    let hi = u64::from(rng.next_u32() >> 5);
    let lo = u64::from(rng.next_u32() >> 6);
    ((hi << 26) | lo) as f64 / (1_u64 << 53) as f64
}

fn distance(a: &Point, b: &Point) -> f64 {
    a.iter().zip(b).map(|(u, v)| (u - v).powi(2)).sum()
}

// With equal sample weights, RandomState.choice(..., replace=False, p=...)
// samples a batch, keeps first occurrences, then reweights the remainder.
fn random_rows(n: usize, rng: &mut Mt) -> [usize; K] {
    let mut available: Vec<_> = (0..n).collect();
    let mut indices = [0; K];
    let mut count = 0;
    while count < K {
        let batch = K - count;
        for _ in 0..batch {
            let index = available[(uniform(rng) * available.len() as f64) as usize];
            if !indices[..count].contains(&index) {
                indices[count] = index;
                count += 1;
            }
        }
        if count < K {
            available.retain(|i| !indices[..count].contains(i));
        }
    }
    indices
}

fn plus_plus(x: &[Point], rng: &mut Mt) -> Centers {
    let first = x[(uniform(rng) * x.len() as f64) as usize];
    let mut centers = [first; K];
    let mut nearest: Vec<_> = x.iter().map(|p| distance(p, &first)).collect();
    let mut cumulative = vec![0.; x.len()];
    for center in &mut centers[1..] {
        let mut total = 0.;
        for (sum, &d) in cumulative.iter_mut().zip(&nearest) {
            total += d;
            *sum = total;
        }
        // Greedy k-means++: 2 + floor(ln(10)) = 4 candidate points. Choose
        // the one with the smallest total remaining squared distance.
        let mut best = f64::INFINITY;
        for _ in 0..4 {
            let target = uniform(rng) * total;
            let candidate = &x[cumulative.partition_point(|&v| v < target)];
            let potential = x
                .iter()
                .zip(&nearest)
                .map(|(p, &d)| d.min(distance(p, candidate)))
                .sum::<f64>();
            if potential < best {
                *center = *candidate;
                best = potential;
            }
        }
        for (d, p) in nearest.iter_mut().zip(x) {
            *d = d.min(distance(p, center));
        }
    }
    centers
}

fn nearest(p: &Point, centers: &Centers) -> (usize, f64) {
    let mut best = (0, f64::INFINITY);
    for (i, c) in centers.iter().enumerate() {
        let d = distance(p, c);
        if d < best.1 {
            best = (i, d);
        }
    }
    best
}

pub(super) struct Fit {
    pub ids: Vec<u8>,
    pub inertia: f64,
    pub iterations: usize,
}

fn lloyd(x: &[Point], mut centers: Centers, tol: f64) -> Result<Fit> {
    let mut ids = vec![u8::MAX; x.len()];
    for iterations in 1..=LIMIT {
        let mut updated = [[0.; FEATURES]; K];
        let mut counts = [0_usize; K];
        let mut changed = false;
        for (p, id) in x.iter().zip(&mut ids) {
            let (cluster, _) = nearest(p, &centers);
            changed |= *id != cluster as u8;
            *id = cluster as u8;
            counts[cluster] += 1;
            for (sum, &v) in updated[cluster].iter_mut().zip(p) {
                *sum += v;
            }
        }
        for (mean, n) in updated.iter_mut().zip(counts) {
            ensure!(n > 0, "empty cluster in Digits reference track");
            for total in mean {
                *total /= n as f64;
            }
        }
        let shift = centers
            .iter()
            .zip(&updated)
            .map(|(a, b)| distance(a, b))
            .sum::<f64>();
        centers = updated;
        if !changed || shift <= tol || iterations == LIMIT {
            // Score assignments against the final means, including a possible
            // tolerance stop before assignments have stabilised.
            let mut inertia = 0.;
            for (p, id) in x.iter().zip(&mut ids) {
                let (cluster, d) = nearest(p, &centers);
                *id = cluster as u8;
                inertia += d;
            }
            return Ok(Fit {
                ids,
                inertia,
                iterations,
            });
        }
    }
    unreachable!()
}

pub(super) fn fit_seed(x: &[Point], init: Init, seed: u32, tol: f64) -> Result<(Vec<Fit>, usize)> {
    let mut rng = Mt::new(seed);
    let mut fits = Vec::with_capacity(RESTARTS);
    // One continuous random stream per seed, not a reseed per restart.
    for _ in 0..RESTARTS {
        let centers = match init {
            Init::PlusPlus => plus_plus(x, &mut rng),
            Init::Random => random_rows(x.len(), &mut rng).map(|i| x[i]),
        };
        fits.push(lloyd(x, centers, tol)?);
    }
    let winner = (0..RESTARTS)
        .min_by(|&a, &b| fits[a].inertia.total_cmp(&fits[b].inertia))
        .unwrap();
    Ok((fits, winner))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_random_state_weighted_draws_with_and_without_collisions() {
        assert_eq!(
            random_rows(1797, &mut Mt::new(0)),
            [986, 1285, 1083, 979, 761, 1160, 786, 1602, 1731, 689]
        );
        assert_eq!(
            random_rows(10, &mut Mt::new(0)),
            [5, 7, 6, 4, 8, 9, 3, 2, 1, 0]
        );
    }

    #[test]
    fn standardisation_and_lloyd_preserve_ten_separated_pairs() -> Result<()> {
        let mut x = [[7.; FEATURES]; K * 2];
        for (i, p) in x.iter_mut().enumerate() {
            p[0] = (i / 2 * 10 + i % 2) as f64;
        }
        let constants = standardize(&mut x);
        assert_eq!(constants, (1..FEATURES).collect::<Vec<_>>());
        assert!(x.iter().all(|p| p[1..].iter().all(|v| *v == 0.)));
        let fit = lloyd(&x, std::array::from_fn(|i| x[i * 2]), 0.)?;
        assert_eq!(fit.iterations, 2);
        assert!(
            fit.ids
                .iter()
                .enumerate()
                .all(|(i, &v)| v as usize == i / 2)
        );
        assert!((fit.inertia - 5. / 825.25).abs() < 1e-12);
        Ok(())
    }
}
