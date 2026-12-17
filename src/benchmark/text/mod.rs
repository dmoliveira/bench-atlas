//! Comparable supervised text baselines. Fit on labelled train only, predict
//! the complete test set once, then rescore fixed predictions on a subset.
mod features;
mod linear;

use super::{ConfusionSummary, Details, Measurement, classification::argmax, summarize_confusion};
use crate::{inventory, prepare::Prepared};
use anyhow::{Context, Result, ensure};
use features::Features;
use linear::Loss;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{Read, Write},
};

#[derive(Debug, Serialize, Clone)]
pub struct Vocabulary {
    pub terms: usize,
    pub zero_train: usize,
    pub zero_test: usize,
}

impl From<&Features> for Vocabulary {
    fn from(data: &Features) -> Self {
        Self {
            terms: data.terms(),
            zero_train: data.train.iter().filter(|row| row.is_empty()).count(),
            zero_test: data.test.iter().filter(|row| row.is_empty()).count(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TextSubset {
    pub selection: &'static str,
    /// Same encoding as test.ids, retaining only the scored source ordinals.
    pub ids_sha256: String,
    pub rows: usize,
    pub correct: usize,
    pub accuracy: f64,
    pub macro_f1: f64,
    pub confusion: Vec<Vec<usize>>,
}

#[derive(Debug, Serialize)]
pub struct TextReport {
    #[serde(flatten)]
    pub full: ConfusionSummary,
    pub confusion: Vec<Vec<usize>>,
    /// SHA-256 over one byte per predicted class (one-based), in test order.
    pub predictions_sha256: String,
    pub sensitivity: TextSubset,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vocabulary: Option<Vocabulary>,
}

#[derive(Debug, Serialize)]
pub struct MetadataComparison {
    #[serde(flatten)]
    pub report: TextReport,
    pub correct_only_cleaned: usize,
    pub correct_only_unfiltered: usize,
}

struct Corpus {
    text: Vec<String>,
    labels: Vec<usize>,
}

impl Corpus {
    fn read(input: impl Read, k: usize) -> Result<Self> {
        let mut reader = csv::Reader::from_reader(input);
        ensure!(
            reader.headers()?.iter().eq(["text", "target"]),
            "unexpected text schema"
        );
        let mut text = Vec::new();
        let mut labels = Vec::new();
        let mut row = csv::StringRecord::new();
        while reader.read_record(&mut row)? {
            let label: usize = row[1].parse()?;
            ensure!((1..=k).contains(&label), "unknown document label");
            text.push(row[0].into());
            labels.push(label - 1);
        }
        Ok(Self { text, labels })
    }
}

// Count model with empirical training priors and one pseudo-count per
// class/term. The only data read here from test are the sparse input vectors.
fn naive_bayes(data: &Features, y: &[usize], counts: &[usize]) -> Vec<usize> {
    let mut weights = vec![vec![1.; data.terms()]; counts.len()];
    let mut totals = vec![data.terms() as f64; counts.len()];
    for (&class, row) in y.iter().zip(&data.train) {
        for &(id, count) in row {
            weights[class][id] += count;
            totals[class] += count;
        }
    }
    for (row, total) in weights.iter_mut().zip(totals) {
        for weight in row {
            *weight = (*weight / total).ln();
        }
    }
    let prior: Vec<_> = counts
        .iter()
        .map(|&n| (n as f64 / y.len() as f64).ln())
        .collect();
    data.test
        .iter()
        .map(|row| {
            argmax(
                weights
                    .iter()
                    .zip(&prior)
                    .map(|(w, p)| p + row.iter().map(|&(i, n)| n * w[i]).sum::<f64>()),
            )
        })
        .collect()
}

struct Evaluation<'a> {
    truth: &'a [usize],
    test_ids: &'a [usize],
    k: usize,
    selection: &'static str,
    keep: Vec<bool>,
}

impl Evaluation<'_> {
    fn report(&self, predictions: &[usize], vocabulary: Option<Vocabulary>) -> Result<TextReport> {
        ensure!(
            self.truth.len() == predictions.len()
                && self.keep.len() == self.truth.len()
                && self.test_ids.len() == self.truth.len(),
            "misaligned text predictions"
        );
        let mut confusion = vec![vec![0; self.k]; self.k];
        let mut subset = confusion.clone();
        let mut hash = Sha256::new();
        let mut ids = Sha256::new();
        for (i, (&actual, &guess)) in self.truth.iter().zip(predictions).enumerate() {
            ensure!(actual < self.k && guess < self.k, "invalid text prediction");
            confusion[actual][guess] += 1;
            hash.update([(guess + 1) as u8]);
            if self.keep[i] {
                writeln!(ids, "{}", self.test_ids[i])?;
                subset[actual][guess] += 1;
            }
        }
        let retained = summarize_confusion(&subset)?;
        Ok(TextReport {
            full: summarize_confusion(&confusion)?,
            confusion,
            predictions_sha256: format!("{:x}", hash.finalize()),
            sensitivity: TextSubset {
                selection: self.selection,
                ids_sha256: format!("{:x}", ids.finalize()),
                rows: retained.rows,
                correct: retained.correct,
                accuracy: retained.accuracy,
                macro_f1: retained.macro_f1,
                confusion: subset,
            },
            vocabulary,
        })
    }
}

// Fit a fresh vocabulary and SVM with all header, footer and quotation text
// restored. The nonblank mask is still the one from the cleaned test set.
fn compare_metadata(
    posts: &[String],
    train_labels: &[usize],
    evaluation: &Evaluation<'_>,
    cleaned: &[usize],
) -> Result<MetadataComparison> {
    ensure!(
        posts.len() == train_labels.len() + cleaned.len(),
        "misaligned original messages"
    );
    let (train, test) = posts.split_at(train_labels.len());
    let mut data = Features::new(train, test)?;
    data.tfidf();
    let predictions = linear::predict(&data, train_labels, evaluation.k, Loss::SquaredHinge)?;
    let mut correct_only_cleaned = 0;
    let mut correct_only_unfiltered = 0;
    for ((c, u), label) in cleaned.iter().zip(&predictions).zip(evaluation.truth) {
        correct_only_cleaned += usize::from(c == label && u != label);
        correct_only_unfiltered += usize::from(c != label && u == label);
    }
    Ok(MetadataComparison {
        report: evaluation.report(&predictions, Some(Vocabulary::from(&data)))?,
        correct_only_cleaned,
        correct_only_unfiltered,
    })
}

pub(super) fn run(prepared: &Prepared) -> Result<(&'static str, Vec<Measurement>)> {
    let profile = prepared.profile();
    let news = profile.id == "news";
    let k = profile.class_names.len();
    let train = Corpus::read(prepared.train_csv(), k)?;
    let test = Corpus::read(prepared.test_csv(), k)?;
    let mut counts = vec![0; k];
    for &c in &train.labels {
        counts[c] += 1;
    }
    ensure!(!counts.contains(&0) && k >= 2, "empty training class");
    let (metric, selection, keep, model, loss) = if news {
        (
            "Macro-F1",
            "nonblank after cleaning",
            test.text.iter().map(|s| !inventory::blank(s)).collect(),
            "TF-IDF + linear SVM",
            Loss::SquaredHinge,
        )
    } else {
        let seen: HashSet<_> = train.text.iter().collect();
        (
            "Accuracy",
            "no exact labelled training match",
            test.text.iter().map(|s| !seen.contains(s)).collect(),
            "TF-IDF + logistic regression",
            Loss::Logistic,
        )
    };
    let evaluation = Evaluation {
        truth: &test.labels,
        test_ids: prepared.indices().1,
        k,
        selection,
        keep,
    };
    let measurement = |model, report: TextReport, unfiltered| Measurement {
        model,
        score: if news {
            report.full.macro_f1
        } else {
            report.full.accuracy
        },
        details: Details::Text {
            report: Box::new(report),
            unfiltered,
        },
    };
    let majority = argmax(counts.iter().map(|&n| n as f64));
    let mut data = Features::new(&train.text, &test.text)?;
    let vocab = Vocabulary::from(&data);
    let nb = naive_bayes(&data, &train.labels, &counts);
    data.tfidf();
    let linear = linear::predict(&data, &train.labels, k, loss)?;
    drop(data);
    let unfiltered = if news {
        let posts = prepared
            .original_posts()
            .context("missing original Newsgroups comparator")?;
        Some(Box::new(compare_metadata(
            posts,
            &train.labels,
            &evaluation,
            &linear,
        )?))
    } else {
        None
    };
    Ok((
        metric,
        vec![
            measurement(
                "Training majority",
                evaluation.report(&vec![majority; test.labels.len()], None)?,
                None,
            ),
            measurement(
                "Multinomial NB",
                evaluation.report(&nb, Some(vocab.clone()))?,
                None,
            ),
            measurement(model, evaluation.report(&linear, Some(vocab))?, unfiltered),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_keeps_predictions_and_includes_absent_classes_in_macro_f1() -> Result<()> {
        let eval = Evaluation {
            truth: &[0, 0, 1, 1],
            test_ids: &[25, 7, 2, 4],
            k: 2,
            selection: "test subset",
            keep: vec![true, true, false, false],
        };
        let result = eval.report(&[0, 1, 1, 1], None)?;
        assert_eq!(result.full.correct, 3);
        assert_eq!(result.sensitivity.rows, 2);
        assert_eq!(
            result.sensitivity.ids_sha256,
            format!("{:x}", Sha256::digest(b"25\n7\n"))
        );
        assert_eq!(result.sensitivity.confusion, [vec![1, 1], vec![0, 0]]);
        assert_eq!(result.sensitivity.macro_f1, 1. / 3.);
        assert!(eval.report(&[0, 0], None).is_err());
        Ok(())
    }
}
