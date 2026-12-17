<img align="right" width="88" alt="" src="symbol.webp">

# Concrete Strength

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/concrete/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict measured compressive strength from seven concrete constituents and curing age. Constituents are in kilograms per cubic metre, age is in days and strength is in megapascals.

**Steward & edition:** I-Cheng Yeh · UCI Machine Learning Repository · [Original source](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Engineering · Regression |
| Scale | 1,030 |
| Structure | 8 numeric features |
| Split | 824 train / 206 test |
| Primary metric | RMSE ↓ · lower is better |
| Missing cells | 0 |
| Repeated rows | 25 |
| Source evidence | Measured |

Mean 35.82 MPa. Range 2.33 to 82.60. Six test rows also occur in training. Report a separate grouped split by mix for robustness.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**random 80/20 · seed 42.** Response: MPa.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 824 | 206 |
| Target mean | 35.858 | 35.658 |
| Population standard deviation | 16.855 | 16.052 |
| Target range | 2.332 – 82.599 | 4.828 – 75.498 |
| CSV bytes | 39977 | 10006 |

**Split checks:** 0 shared source row IDs · 6 test rows with an identical training row after projection. [Compared 9270 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Random split. Predict compressive strength in MPa from mix and age.

Mixtures can recur at several ages. Group on the seven constituent amounts, excluding age, to test a new formulation. Keep that result separate from the random holdout; repeated measurements make it easier to interpolate.

### Reference results

| Run | Model | Training | Test | RMSE |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 824 | 206 | 5.464562 |
| macOS arm64 | Extra Trees | 824 | 206 | 5.424042 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Random 80/20 holdout with seed 42.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Ridge, Extra Trees. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) · 34.4 kB before extraction. Revision: `uci-165`.

From the repository root with Rust and Make:

```sh
make plan ID=concrete
make download ID=concrete
make verify ID=concrete
make prepare ID=concrete
```

Cache directory: `data/raw/concrete/uci-165/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [concrete.zip](https://archive.ics.uci.edu/static/public/165/concrete+compressive+strength.zip) · 34444 bytes · SHA-256 `dad85d14de8aee4e07479daa774e6b569a313715b71a3b92c95a07cf91c2c9a7`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/concrete/uci-165/`. `make profile ID=concrete` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=concrete
make parity ID=concrete
make compare GROUP=concrete
```

The labelled CSV splits and score are written to `out/concrete/`.


## 📚 Sources and related work

- [Yeh · Modeling of strength of high-performance concrete using artificial neural networks](https://doi.org/10.1016/S0008-8846(98)00165-3)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
