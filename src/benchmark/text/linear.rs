//! Dual coordinate descent, C=1, no intercept. A separate binary problem
//! per topic; positive versus negative for the binary sentiment task.
use super::features::{Features, SparseRow};
use crate::prepare::shuffle;
use anyhow::{Result, bail, ensure};
use rand_mt::Mt;
use rayon::prelude::*;

#[derive(Clone, Copy)]
pub(super) enum Loss {
    SquaredHinge,
    Logistic,
}

fn dot(row: &SparseRow, w: &[f64]) -> f64 {
    row.iter().map(|&(i, x)| w[i] * x).sum()
}

impl Loss {
    // Solve for a single dual coefficient a, holding all others fixed.
    // margin = y_i <w,x_i>, q = ||x_i||²; w already includes old*y_i*x_i.
    fn update(self, old: f64, margin: f64, q: f64) -> f64 {
        match self {
            Self::SquaredHinge => (old + (1. - margin - 0.5 * old) / (q + 0.5)).max(0.),
            Self::Logistic => {
                // a = sigmoid(-(margin + q*(a-old))). The derivative of the
                // residual is >= 1, including for an empty document (q=0).
                let mut a = old;
                for _ in 0..8 {
                    let p = 1. / (1. + (margin + q * (a - old)).exp());
                    let step = (a - p) / (1. + q * p * (1. - p));
                    a = (a - step).clamp(0., 1.);
                    if step.abs() < 1e-14 {
                        break;
                    }
                }
                a
            }
        }
    }

    fn fit(self, data: &Features, labels: &[usize], positive: usize) -> Result<Vec<f64>> {
        ensure!(
            labels.len() == data.train.len(),
            "misaligned training documents"
        );
        let mut weights = vec![0.; data.terms()];
        let mut coeff = vec![0.; labels.len()];
        let mut order: Vec<_> = (0..labels.len()).collect();
        let mut rng = Mt::new(42);
        for _ in 0..1000 {
            shuffle(&mut order, &mut rng);
            let mut largest = 0_f64;
            for &i in &order {
                let row = &data.train[i];
                let sign = if labels[i] == positive { 1. } else { -1. };
                let margin = sign * dot(row, &weights);
                let q = if row.is_empty() { 0. } else { 1. };
                let next = self.update(coeff[i], margin, q);
                let step = sign * (next - coeff[i]);
                if step != 0. {
                    largest = largest.max(step.abs());
                    for &(j, x) in row {
                        weights[j] += step * x;
                    }
                    coeff[i] = next;
                }
            }
            if largest <= 1e-8 {
                ensure!(
                    weights.iter().all(|w| w.is_finite()),
                    "non-finite text model"
                );
                return Ok(weights);
            }
        }
        bail!("linear model did not converge for class {}", positive + 1)
    }
}

pub(super) fn predict(
    data: &Features,
    labels: &[usize],
    classes: usize,
    loss: Loss,
) -> Result<Vec<usize>> {
    if classes == 2 {
        let w = loss.fit(data, labels, 1)?;
        return Ok(data
            .test
            .iter()
            .map(|row| usize::from(dot(row, &w) > 0.))
            .collect());
    }
    let weights: Vec<_> = (0..classes)
        .into_par_iter()
        .map(|c| loss.fit(data, labels, c))
        .collect::<Result<_>>()?;
    Ok(data
        .test
        .iter()
        .map(|row| super::argmax(weights.iter().map(|w| dot(row, w))))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regularized_optima_on_a_single_feature_and_zero_vector_ties() -> Result<()> {
        // Two positive unit vectors, one negative unit vector. For squared
        // hinge, dL/dw = w - 4(1-w) + 2(1+w) = 7w - 2 at the optimum.
        let train = ["red", "red", "red"].map(String::from);
        let mut x = Features::new(&train, &["red".into(), "other".into()])?;
        x.tfidf();
        let y = [1, 1, 0];
        let hinge = Loss::SquaredHinge.fit(&x, &y, 1)?[0];
        assert!((hinge - 2. / 7.).abs() < 1e-7);
        let logit = Loss::Logistic.fit(&x, &y, 1)?[0];
        assert!((logit + 1. - 3. / (1. + logit.exp())).abs() < 1e-7);
        assert_eq!(predict(&x, &y, 2, Loss::Logistic)?, [1, 0]);
        Ok(())
    }
}
