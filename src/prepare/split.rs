//! Zero-based source ordinals are assigned before projection, sorting or shuffling.
//! Random partitions reproduce NumPy RandomState + sklearn.model_selection 1.8.
use anyhow::{Result, ensure};
use rand_mt::Mt;
use std::collections::BTreeMap;

pub(super) const SEED: u32 = 42;

#[derive(Debug)]
pub(super) struct Split {
    pub train: Vec<usize>,
    pub test: Vec<usize>,
    pub method: &'static str,
    pub seed: Option<u32>,
}

// RandomState draws from the smallest covering bit mask, rejecting the excess.
// Using modulo or a generic uniform distribution changes all later permutations.
pub(crate) fn shuffle(indices: &mut [usize], rng: &mut Mt) {
    for i in (1..indices.len()).rev() {
        let mask = u32::MAX >> (i as u32).leading_zeros();
        let j = loop {
            let j = (rng.next_u32() & mask) as usize;
            if j <= i {
                break j;
            }
        };
        indices.swap(i, j);
    }
}

impl Split {
    pub fn official(n: usize, cut: usize, method: &'static str) -> Result<Self> {
        ensure!(cut > 0 && cut < n, "empty partition");
        Ok(Self {
            train: (0..cut).collect(),
            test: (cut..n).collect(),
            seed: None,
            method,
        })
    }

    pub fn chronological(times: &[u64]) -> Result<Self> {
        let mut order: Vec<_> = (0..times.len()).collect();
        order.sort_by_key(|&i| times[i]);
        let mut cut = 4 * times.len() / 5;
        while cut > 0 && times[order[cut - 1]] == times[order[cut]] {
            cut -= 1;
        }
        ensure!(cut > 0, "no earlier timestamps for training");
        let test = order.split_off(cut);
        Ok(Self {
            train: order,
            test,
            seed: None,
            method: "chronological 80/20 · stable order, boundary ties in test",
        })
    }

    pub fn random(n: usize) -> Result<Self> {
        ensure!(
            (2..=u32::MAX as usize).contains(&n),
            "invalid random split size"
        );
        let mut test: Vec<_> = (0..n).collect();
        shuffle(&mut test, &mut Mt::new(SEED));
        let train = test.split_off(n.div_ceil(5));
        Ok(Self {
            train,
            test,
            seed: Some(SEED),
            method: "random 80/20",
        })
    }

    pub fn stratified(labels: &[u8]) -> Result<Self> {
        let n = labels.len();
        ensure!(n <= u32::MAX as usize, "too many rows for RandomState");
        let mut groups = BTreeMap::<u8, Vec<usize>>::new();
        for (i, &class) in labels.iter().enumerate() {
            groups.entry(class).or_default().push(i);
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        let n_train = n - n.div_ceil(5);
        ensure!(
            !groups.is_empty()
                && groups.iter().all(|g| g.len() >= 2)
                && n_train.min(n - n_train) >= groups.len(),
            "not enough observations for stratification"
        );
        let mut rng = Mt::new(SEED);
        // Allocate training seats by largest fractional remainder. sklearn breaks
        // ties with a without-replacement draw before shuffling within classes.
        let quota: Vec<_> = groups
            .iter()
            .map(|g| g.len() as f64 / n as f64 * n_train as f64)
            .collect();
        let mut counts: Vec<_> = quota.iter().map(|q| *q as usize).collect();
        let mut left = n_train - counts.iter().sum::<usize>();
        let mut order: Vec<_> = (0..groups.len()).collect();
        order.sort_by(|&a, &b| quota[b].fract().total_cmp(&quota[a].fract()));
        for tied in order.chunk_by_mut(|&a, &b| quota[a].fract() == quota[b].fract()) {
            if left == 0 {
                break;
            }
            shuffle(tied, &mut rng);
            for &i in tied.iter().take(left) {
                counts[i] += 1;
                left -= 1;
            }
        }
        let mut train = Vec::with_capacity(n_train);
        let mut test = Vec::with_capacity(n - n_train);
        for (rows, count) in groups.iter_mut().zip(counts) {
            shuffle(rows, &mut rng);
            train.extend_from_slice(&rows[..count]);
            test.extend_from_slice(&rows[count..]);
        }
        shuffle(&mut train, &mut rng);
        shuffle(&mut test, &mut rng);
        Ok(Self {
            train,
            test,
            seed: Some(SEED),
            method: "stratified 80/20",
        })
    }

    pub fn validate(&self, rows: usize) -> Result<()> {
        ensure!(
            !self.train.is_empty() && !self.test.is_empty(),
            "empty partition"
        );
        ensure!(
            self.train.len() + self.test.len() == rows,
            "split does not cover source"
        );
        let mut seen = vec![false; rows];
        for &id in self.train.iter().chain(&self.test) {
            ensure!(id < rows && !seen[id], "duplicate or invalid row ID {id}");
            seen[id] = true;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_numpy_random_state_42() -> Result<()> {
        let s = Split::random(10)?;
        assert_eq!(s.train, [5, 0, 7, 2, 9, 4, 3, 6]);
        assert_eq!(s.test, [8, 1]);
        Ok(())
    }

    #[test]
    fn timestamp_ties_move_together_and_remain_stable() -> Result<()> {
        let s = Split::chronological(&[4, 1, 2, 4, 3])?;
        assert_eq!(s.train, [1, 2, 4]);
        assert_eq!(s.test, [0, 3]);
        assert!(Split::chronological(&[3, 3, 3]).is_err());
        Ok(())
    }

    #[test]
    fn rejects_overlap_even_if_counts_are_correct() -> Result<()> {
        let mut s = Split::stratified(&[1, 1, 0, 0, 1, 1, 0, 0, 1, 0])?;
        s.validate(10)?;
        s.test[0] = s.train[0];
        assert!(s.validate(10).is_err());
        Ok(())
    }
}
