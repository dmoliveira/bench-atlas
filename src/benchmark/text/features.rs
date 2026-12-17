//! Unigram counts and smoothed sublinear TF-IDF. The vocabulary is created
//! only while visiting training documents, in deterministic first-seen order.
use anyhow::{Result, ensure};
use std::collections::HashMap;

pub(super) type SparseRow = Vec<(usize, f64)>;

pub(super) struct Features {
    pub train: Vec<SparseRow>,
    pub test: Vec<SparseRow>,
    idf: Vec<f64>,
}

fn counts(text: &str, lookup: impl FnMut(&str) -> Option<usize>) -> SparseRow {
    let lower = text.to_ascii_lowercase();
    let mut terms: Vec<_> = lower
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|token| token.len() >= 2)
        .filter_map(lookup)
        .collect();
    terms.sort_unstable();
    terms
        .chunk_by(|a, b| a == b)
        .map(|same| (same[0], same.len() as f64))
        .collect()
}

impl Features {
    pub fn new(train: &[String], test: &[String]) -> Result<Self> {
        let mut dict = HashMap::<String, usize>::new();
        let mut df = Vec::new();
        let mut rows = Vec::with_capacity(train.len());
        for text in train {
            let row = counts(text, |term| {
                if let Some(&id) = dict.get(term) {
                    return Some(id);
                }
                let id = dict.len();
                dict.insert(term.to_owned(), id);
                df.push(0usize);
                Some(id)
            });
            for &(id, _) in &row {
                df[id] += 1;
            }
            rows.push(row);
        }
        let mut idf = Vec::new();
        let mut remap = vec![None; df.len()];
        for (i, n) in df.into_iter().enumerate().filter(|&(_, n)| n >= 2) {
            remap[i] = Some(idf.len());
            idf.push(1. + ((train.len() + 1) as f64 / (n + 1) as f64).ln());
        }
        ensure!(!idf.is_empty(), "no terms occur in two training documents");
        for row in &mut rows {
            row.retain_mut(|(id, _)| {
                if let Some(new) = remap[*id] {
                    *id = new;
                    true
                } else {
                    false
                }
            });
        }
        let test = test
            .iter()
            .map(|text| counts(text, |term| remap[*dict.get(term)?]))
            .collect();
        Ok(Self {
            train: rows,
            test,
            idf,
        })
    }

    pub fn terms(&self) -> usize {
        self.idf.len()
    }

    /// Transform in place after the count model has finished. Empty documents
    /// and documents without a known word keep a zero vector.
    pub fn tfidf(&mut self) {
        for row in self.train.iter_mut().chain(&mut self.test) {
            let mut square = 0.;
            for (id, x) in &mut *row {
                *x = (1. + x.ln()) * self.idf[*id];
                square += *x * *x;
            }
            let norm = square.sqrt();
            for (_, x) in row {
                *x /= norm;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_out_words_never_enter_the_vocabulary_or_idf() -> Result<()> {
        let train = ["Rust x 7 aa", "RUST rust one_off", "AA", ""].map(String::from);
        let test = ["ONE_OFF rust rust", "aa one_off", "UNSEEN", "rust AA"].map(String::from);
        let mut data = Features::new(&train, &test)?;
        assert_eq!(data.terms(), 2);
        assert_eq!(data.test[0], vec![(0, 2.)]);
        assert_eq!(data.test[1], vec![(1, 1.)]);
        assert!(data.test[2].is_empty());
        assert_eq!(data.idf, [1. + (5_f64 / 3.).ln(); 2]);
        data.tfidf();
        assert_eq!(data.test[0], vec![(0, 1.)]);
        assert!((data.test[3][0].1 - 0.5_f64.sqrt()).abs() < 1e-14);
        assert!(data.train[3].is_empty());
        Ok(())
    }
}
