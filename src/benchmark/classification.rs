//! Fixed-budget classifiers for the official UCI HAR feature-vector split.
use super::{ClassScore, Details, GroupScores, Measurement};
use crate::prepare::Prepared;
use anyhow::{Context, Result, ensure};
use nalgebra::DMatrix;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Read;

const CLASSES: usize = 6;
const RIDGE_ALPHA: f64 = 1.0;

fn matrix(input: impl Read, rows: usize, features: usize) -> Result<(DMatrix<f64>, Vec<usize>)> {
    let mut reader = csv::Reader::from_reader(input);
    ensure!(
        reader.headers()?.len() == features + 1
            && reader.headers()?.get(features) == Some("target"),
        "expected final activity label"
    );
    let mut x = DMatrix::zeros(rows, features);
    let mut y = Vec::with_capacity(rows);
    for (i, row) in reader.records().enumerate() {
        let row = row?;
        ensure!(i < rows, "unexpected extra row");
        for j in 0..features {
            x[(i, j)] = row[j].parse::<f64>()?;
        }
        let class: usize = row[features].parse()?;
        ensure!((1..=CLASSES).contains(&class), "unknown class");
        y.push(class - 1);
    }
    ensure!(y.len() == rows, "incomplete feature matrix");
    Ok((x, y))
}

fn standardize(train: &mut DMatrix<f64>, test: &mut DMatrix<f64>) {
    for j in 0..train.ncols() {
        let mut values = train.column_mut(j);
        let mean = values.sum() / values.len() as f64;
        let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / values.len() as f64;
        let scale = if variance == 0.0 {
            1.0
        } else {
            variance.sqrt()
        };
        for x in values.iter_mut().chain(test.column_mut(j).iter_mut()) {
            *x = (*x - mean) / scale;
        }
    }
}

// Strict improvement preserves the smallest label when a decision is tied.
pub(super) fn argmax(scores: impl Iterator<Item = f64>) -> usize {
    scores
        .enumerate()
        .fold((0, f64::NEG_INFINITY), |best, (class, score)| {
            if score > best.1 { (class, score) } else { best }
        })
        .0
}

fn centroid(
    train: &DMatrix<f64>,
    y: &[usize],
    counts: &[usize],
    test: &DMatrix<f64>,
) -> Vec<usize> {
    let mut means = DMatrix::<f64>::zeros(counts.len(), train.ncols());
    for j in 0..train.ncols() {
        for (i, &class) in y.iter().enumerate() {
            means[(class, j)] += train[(i, j)];
        }
        for (class, &n) in counts.iter().enumerate() {
            means[(class, j)] /= n as f64;
        }
    }
    test.row_iter()
        .map(|x| argmax(means.row_iter().map(|m| -(m - x).norm_squared())))
        .collect()
}

// Solve the six centred least-squares problems together. The intercept is
// the training class proportion, excluded from the L2 penalty.
fn ridge(
    train: &DMatrix<f64>,
    y: &[usize],
    counts: &[usize],
    test: &DMatrix<f64>,
) -> Result<Vec<usize>> {
    let prior: Vec<_> = counts.iter().map(|&n| n as f64 / y.len() as f64).collect();
    let response = DMatrix::from_fn(y.len(), counts.len(), |i, j| {
        f64::from(y[i] == j) - prior[j]
    });
    let transpose = train.transpose();
    let mut gram = &transpose * train;
    for j in 0..gram.ncols() {
        gram[(j, j)] += RIDGE_ALPHA;
    }
    let weights = gram
        .cholesky()
        .context("ridge factorization failed")?
        .solve(&(transpose * response));
    let scores = test * weights;
    ensure!(
        scores.iter().all(|s| s.is_finite()),
        "non-finite ridge prediction"
    );
    Ok(scores
        .row_iter()
        .map(|row| argmax(row.iter().zip(&prior).map(|(s, p)| s + p)))
        .collect())
}

fn ratio(n: usize, d: usize) -> f64 {
    if d == 0 { 0.0 } else { n as f64 / d as f64 }
}

#[derive(Debug, Serialize)]
pub struct ConfusionSummary {
    pub rows: usize,
    pub correct: usize,
    pub accuracy: f64,
    pub macro_f1: f64,
    pub classes: Vec<ClassScore>,
}

/// Summarize counts with true classes on rows and predictions on columns.
/// Class labels are one-based. Every class enters the macro average, and
/// undefined per-class rates (zero denominator) are assigned zero.
pub fn summarize_confusion(confusion: &[Vec<usize>]) -> Result<ConfusionSummary> {
    ensure!(
        confusion.iter().all(|row| row.len() == confusion.len()),
        "expected square confusion matrix"
    );
    let rows = confusion
        .iter()
        .flatten()
        .copied()
        .try_fold(0usize, usize::checked_add)
        .context("confusion matrix count overflow")?;
    ensure!(
        rows > 0 && rows <= usize::MAX / 2,
        "invalid confusion matrix total"
    );
    let mut classes = Vec::with_capacity(confusion.len());
    let mut correct = 0;
    for (label, row) in confusion.iter().enumerate() {
        let tp = row[label];
        correct += tp;
        let support = row.iter().sum();
        let predicted_count = confusion.iter().map(|r| r[label]).sum();
        classes.push(ClassScore {
            label: label + 1,
            support,
            precision: ratio(tp, predicted_count),
            recall: ratio(tp, support),
            f1: ratio(2 * tp, support + predicted_count),
        });
    }
    Ok(ConfusionSummary {
        rows,
        correct,
        accuracy: ratio(correct, rows),
        macro_f1: classes.iter().map(|c| c.f1).sum::<f64>() / classes.len() as f64,
        classes,
    })
}

fn evaluate(
    model: &'static str,
    truth: &[usize],
    predicted: &[usize],
    participants: &[u32],
    k: usize,
) -> Result<Measurement> {
    ensure!(
        !truth.is_empty() && truth.len() == predicted.len() && truth.len() == participants.len(),
        "misaligned predictions or participants"
    );
    let empty = || vec![vec![0; k]; k];
    let mut confusion = empty();
    let mut grouped = BTreeMap::new();
    for ((&actual, &guess), &participant) in truth.iter().zip(predicted).zip(participants) {
        ensure!(actual < k && guess < k, "label outside confusion matrix");
        confusion[actual][guess] += 1;
        grouped.entry(participant).or_insert_with(empty)[actual][guess] += 1;
    }
    let mut summary = GroupScores {
        count: grouped.len(),
        min: 1.,
        mean: 0.,
        max: 0.,
    };
    for matrix in grouped.values() {
        let participant = summarize_confusion(matrix)?;
        ensure!(
            participant.classes.iter().all(|c| c.support > 0),
            "participant missing an activity"
        );
        let f1 = participant.macro_f1;
        summary.mean += f1;
        summary.min = summary.min.min(f1);
        summary.max = summary.max.max(f1);
    }
    summary.mean /= summary.count as f64;
    let pooled = summarize_confusion(&confusion)?;
    Ok(Measurement {
        model,
        score: pooled.macro_f1,
        details: Details::Multiclass {
            accuracy: pooled.accuracy,
            classes: pooled.classes,
            confusion,
            participant_macro_f1: summary,
        },
    })
}

pub(super) fn run(prepared: &Prepared) -> Result<Vec<Measurement>> {
    let p = prepared.profile();
    let (mut train, y) = matrix(prepared.train_csv(), p.train.target.rows, p.features)?;
    let (mut test, truth) = matrix(prepared.test_csv(), p.test.target.rows, p.features)?;
    let mut counts = [0; CLASSES];
    for &label in &y {
        counts[label] += 1;
    }
    ensure!(!counts.contains(&0), "empty training class");
    let majority = argmax(counts.iter().map(|&n| n as f64));
    let raw = centroid(&train, &y, &counts, &test);
    standardize(&mut train, &mut test);
    let scaled = centroid(&train, &y, &counts, &test);
    let linear = ridge(&train, &y, &counts, &test)?;
    // Resolve participant IDs only for evaluation. Never append them to x.
    let groups = prepared.groups().context("missing HAR participants")?;
    let participants: Vec<_> = prepared.indices().1.iter().map(|&i| groups[i]).collect();
    [
        ("Training majority", vec![majority; test.nrows()]),
        ("Nearest centroid", raw),
        ("Standardised nearest centroid", scaled),
        ("Standardised ridge (α = 1)", linear),
    ]
    .into_iter()
    .map(|(name, preds)| evaluate(name, &truth, &preds, &participants, CLASSES))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confusion_requires_complete_bounded_counts() {
        assert!(summarize_confusion(&[vec![1, 2], vec![3]]).is_err());
        assert!(summarize_confusion(&[vec![0]]).is_err());
        assert!(summarize_confusion(&[vec![usize::MAX, 1], vec![0, 1]]).is_err());
    }

    #[test]
    fn reports_macro_f1_not_accuracy_with_unpredicted_class() -> Result<()> {
        let run = evaluate("fixture", &[0, 0, 1, 1, 2], &[0, 1, 1, 1, 0], &[42; 5], 3)?;
        // F1 classes = 2/(2+2), 4/(2+3), 0/(1+0).
        assert!((run.score - 1.3 / 3.).abs() < 1e-14);
        let Details::Multiclass {
            accuracy,
            classes,
            confusion,
            ..
        } = run.details
        else {
            unreachable!()
        };
        assert_eq!(accuracy, 0.6);
        assert_eq!(classes[2].precision, 0.);
        assert_eq!(confusion[2], [1, 0, 0]);
        Ok(())
    }

    #[test]
    fn participant_average_does_not_weight_by_window_count() -> Result<()> {
        // Subject 7: four correct. Subject 5: two incorrect. Interleaved rows.
        let y = [0, 0, 1, 0, 1, 1];
        let preds = [0, 1, 1, 0, 0, 1];
        let result = evaluate("fixture", &y, &preds, &[7, 5, 7, 7, 5, 7], 2)?;
        let Details::Multiclass {
            participant_macro_f1: summary,
            ..
        } = result.details
        else {
            unreachable!()
        };
        assert_eq!(result.score, 2. / 3.);
        assert_eq!(
            (summary.count, summary.min, summary.mean, summary.max),
            (2, 0., 0.5, 1.)
        );
        assert!(evaluate("fixture", &y, &preds, &[7, 5, 7, 7, 7, 7], 2).is_err());
        Ok(())
    }

    #[test]
    fn standardization_uses_training_only_and_handles_constant_features() {
        let mut a = DMatrix::from_row_slice(2, 2, &[2., 5., 4., 5.]);
        let mut b = DMatrix::from_row_slice(1, 2, &[100., 7.]);
        standardize(&mut a, &mut b);
        assert_eq!(a.as_slice(), &[-1., 1., 0., 0.]);
        assert_eq!(b.as_slice(), &[97., 2.]);
    }

    #[test]
    fn ridge_uses_priors_for_zero_signal_and_centroid_breaks_ties_by_label() -> Result<()> {
        let train = DMatrix::zeros(3, 2);
        let test = DMatrix::zeros(1, 2);
        assert_eq!(ridge(&train, &[0, 1, 1], &[1, 2], &test)?, [1]);
        assert_eq!(centroid(&train, &[0, 1, 1], &[1, 2], &test), [0]);
        Ok(())
    }
}
