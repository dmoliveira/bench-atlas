use super::{Details, Measurement};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;

#[derive(Deserialize)]
struct Rating {
    item: u16,
    target: f64,
}

#[derive(Default)]
struct Mean {
    total: f64,
    count: usize,
}

impl Mean {
    fn add(&mut self, value: f64) {
        self.total += value;
        self.count += 1;
    }
    fn value(&self) -> f64 {
        self.total / self.count as f64
    }
}

pub(super) fn run(train: impl Read, test: impl Read) -> Result<Vec<Measurement>> {
    let mut items = HashMap::<u16, Mean>::new();
    let mut global = Mean::default();
    for record in csv::Reader::from_reader(train).deserialize() {
        let Rating { item, target } = record?;
        items.entry(item).or_default().add(target);
        global.add(target);
    }
    ensure!(global.count > 0, "no training ratings");
    let mut unseen = 0;
    let mut errors = [
        (Mean::default(), Mean::default()),
        (Mean::default(), Mean::default()),
    ];
    for record in csv::Reader::from_reader(test).deserialize() {
        let Rating { item, target } = record?;
        let mean = items.get(&item).unwrap_or_else(|| {
            unseen += 1;
            &global
        });
        for ((mse, mae), pred) in errors.iter_mut().zip([global.value(), mean.value()]) {
            let diff = target - pred;
            mse.add(diff * diff);
            mae.add(diff.abs());
        }
    }
    ensure!(errors[0].0.count > 0, "no test ratings");
    Ok(["Global mean", "Item mean"]
        .into_iter()
        .zip(errors)
        .map(|(model, (mse, mae))| Measurement {
            model,
            score: mse.value().sqrt(),
            details: Details::Recommendation {
                mae: mae.value(),
                unseen_item_ratings: unseen,
                training_items: items.len(),
            },
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unseen_films_use_only_the_training_mean() -> Result<()> {
        let train = "user,item,target\n1,10,1\n2,10,3\n2,11,5\n";
        let test = "user,item,target\n3,10,2\n3,12,5\n4,12,3\n";
        let results = run(train.as_bytes(), test.as_bytes())?;
        assert!((results[1].score - (4.0f64 / 3.0).sqrt()).abs() < 1e-14);
        assert!(matches!(
            results[1].details,
            Details::Recommendation {
                unseen_item_ratings: 2,
                training_items: 2,
                ..
            }
        ));
        Ok(())
    }
}
