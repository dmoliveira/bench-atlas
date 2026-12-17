<img align="right" width="88" alt="" src="symbol.webp">

# Forest CoverType

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cover/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify the dominant forest cover of 30 × 30 metre cells in northern Colorado. Ten continuous terrain variables accompany four wilderness indicators and forty soil indicators.

**Steward & edition:** Jock Blackard, Denis Dean and Charles Anderson · Colorado State University · [Original source](https://archive.ics.uci.edu/dataset/31/covertype)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Environment · Multiclass |
| Scale | 581,012 |
| Structure | 54 predictors, 7 classes |
| Split | 464,809 train / 116,203 test |
| Primary metric | Accuracy ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 0 |
| Source evidence | Measured |

Smallest class 2,747, largest 283,301. Inspect macro-F1 as well as accuracy.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**stratified 80/20 · seed 42.** Response: cover type (1–7).

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 464809 | 116203 |
| Class 1 | 169472 | 42368 |
| Class 2 | 226640 | 56661 |
| Class 3 | 28603 | 7151 |
| Class 4 | 2198 | 549 |
| Class 5 | 7594 | 1899 |
| Class 6 | 13894 | 3473 |
| Class 7 | 16408 | 4102 |
| CSV bytes | 60136010 | 15033733 |

**Split checks:** 0 shared source row IDs · 0 test rows with an identical training row after projection. [Compared 31955660 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Stratified split across seven cover types. Measure tree throughput.

Preserve the labels 1–7 and verify one selected soil and wilderness area per cell. Nearby cells can be similar. For a transfer experiment leave out an area and report class support alongside per-class recall.

### Reference results

| Run | Model | Training | Test | Accuracy |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 464809 | 116203 | 0.759412 |
| macOS arm64 | Extra Trees | 464809 | 116203 | 0.759060 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Stratified 80/20 holdout with seed 42.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Random forest, LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/31/covertype) · 11.25 MB before extraction. Revision: `uci-31`.

From the repository root with Rust and Make:

```sh
make plan ID=cover
make download ID=cover
make verify ID=cover
make prepare ID=cover
```

Cache directory: `data/raw/cover/uci-31/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [cover.zip](https://archive.ics.uci.edu/static/public/31/covertype.zip) · 11251206 bytes · SHA-256 `89a975c2457cd48e824238ae43c5a3cb762e42c4b4078d9b44a4514055105f6d`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/cover/uci-31/`. `make profile ID=cover` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=cover
make parity ID=cover
make compare GROUP=cover
```

The labelled CSV splits and score are written to `out/cover/`.


## 📚 Sources and related work

- [Covertype · scikit-learn dataset loader](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_covtype.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
