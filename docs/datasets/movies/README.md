<img align="right" width="88" alt="" src="symbol.webp">

# MovieLens 100K

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/movies/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict an explicit film rating from user and item identifiers. The 100K release covers September 1997 to April 1998 and retains users with at least 20 ratings.

**Steward & edition:** GroupLens Research · University of Minnesota · [Original source](https://grouplens.org/datasets/movielens/100k/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Media · Recommendation |
| Scale | 100,000 ratings |
| Structure | 943 users, 1,682 films |
| Split | 80,000 train / 20,000 test |
| Primary metric | RMSE ↓ · lower is better |
| Missing cells | 0 |
| Repeated rows | 0 |
| Source evidence | Measured |

100,000 ratings from 1 to 5. About 6.30% of the user–film matrix is observed.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**official u1.base / u1.test (source ordinals concatenated).** Response: rating (1–5).

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 80000 | 20000 |
| Target mean | 3.528 | 3.536 |
| Population standard deviation | 1.119 | 1.154 |
| Target range | 1.000 – 5.000 | 1.000 – 5.000 |
| CSV bytes | 786561 | 192646 |

**Split checks:** 0 shared source row IDs · 0 test rows with an identical training row after projection. [Compared 300000 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Official u1 split. Predict explicit ratings using training item means.

Use u1.base and u1.test. Estimate each movie mean on training ratings only; use the training global mean for unseen items. Report the fallback count. Surprise reports five-fold SVD RMSE 0.934 and SVD++ 0.919, which use a different protocol from u1. GroupLens requires attribution and separate permission for redistribution or commercial use.

### Rust baseline results

| Model | RMSE ↓ | MAE ↓ |
|---|---:|---:|
| Global mean | 1.153676 | 0.968049 |
| Item mean | 1.033411 | 0.827568 |

The training set contains ratings for 1650 films. The item-mean model used the training global mean for 32 test ratings of unseen films. It reduced RMSE by 10.42% relative to predicting the same mean for every rating. Its RMSE agrees with both Python reference scores within 3 × 10⁻¹⁵.

Run `make reproduce ID=movies` to check the split hashes and scores against this macos-aarch64 run. [Methods and limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).

### Reference results

| Run | Model | Training | Test | RMSE |
|---|---|---:|---:|---:|
| Linux x86_64 | Item mean | 80000 | 20000 | 1.033411 |
| macOS arm64 | Item mean | 80000 | 20000 | 1.033411 |

Deterministic item means with a global fallback on the official u1 partition.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Item mean, biased SVD. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[GroupLens Research, University of Minnesota · terms and attribution](https://files.grouplens.org/datasets/movielens/ml-100k-README.txt) · 4.92 MB before extraction. Revision: `ml-100k`.

From the repository root with Rust and Make:

```sh
make plan ID=movies
make download ID=movies
make verify ID=movies
make prepare ID=movies
make reproduce ID=movies
```

Cache directory: `data/raw/movies/ml-100k/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [movies.zip](https://files.grouplens.org/datasets/movielens/ml-100k.zip) · 4924029 bytes · SHA-256 `50d2a982c66986937beb9ffb3aa76efe955bf3d5c6b761f4e3a7cd717c6a3229`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/movies/ml-100k/`. `make profile ID=movies` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=movies
make parity ID=movies
make compare GROUP=movies
```

The labelled CSV splits and score are written to `out/movies/`.


## 📚 Sources and related work

- [Harper and Konstan · The MovieLens Datasets: History and Context](https://doi.org/10.1145/2827872)
- [Related resource · surpriselib.com](https://surpriselib.com/)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
