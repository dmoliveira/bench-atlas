<img align="right" width="88" alt="" src="symbol.webp">

# Breast Cancer Wisconsin

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cancer/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Can measurements of cell nuclei distinguish benign from malignant breast masses? Each case summarises a digitised fine-needle aspirate. Ten measurements appear as means, standard errors and worst values.

**Steward & edition:** W. N. Street, W. H. Wolberg and O. L. Mangasarian · University of Wisconsin · [Original source](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Classification |
| Scale | 569 |
| Structure | 30 numeric features |
| Split | 455 train / 114 test |
| Primary metric | ROC-AUC ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 0 |
| Source evidence | Measured |

212 malignant (37.26%), 357 benign. Atlas treats malignant as 1.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**stratified 80/20 · seed 42.** Response: malignant = 1.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 455 | 114 |
| Positive cases | 170 | 42 |
| Positive rate | 37.363% | 36.842% |
| CSV bytes | 96322 | 24551 |

**Split checks:** 0 shared source row IDs · 0 test rows with an identical training row after projection. [Compared 17639 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Stratified split. Malignant is positive. Check probability estimates.

Exclude the case identifier. Map malignant to 1 before selecting a probability column: the bundled scikit-learn labels use the opposite convention. A stratified sample preserves class proportions but cannot establish clinical performance at another hospital.

### Reference results

| Run | Model | Training | Test | ROC-AUC |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 455 | 114 | 0.997024 |
| macOS arm64 | Extra Trees | 455 | 114 | 0.997024 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Stratified 80/20 holdout with seed 42.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) · 51.3 kB before extraction. Revision: `wdbc-1995`.

From the repository root with Rust and Make:

```sh
make plan ID=cancer
make download ID=cancer
make verify ID=cancer
make prepare ID=cancer
```

Cache directory: `data/raw/cancer/wdbc-1995/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [wdbc.zip](https://archive.ics.uci.edu/static/public/17/breast+cancer+wisconsin+diagnostic.zip) · 51284 bytes · SHA-256 `bc154869ef13f753f9e2b5a17e248cfe1ba4b6721db7c4da9f4880e40b05d3af`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/cancer/wdbc-1995/`. `make profile ID=cancer` computes statistics without exporting data.

For the optional Python reference (uses scikit-learn's bundled copy):

```sh
make setup-reference
make reference ID=cancer
make parity ID=cancer
make compare GROUP=cancer
```

The labelled CSV splits and score are written to `out/cancer/`.


## 📚 Sources and related work

- [Wisconsin Diagnostic Breast Cancer · UCI data record](https://doi.org/10.24432/C5DW2B)
- [Related resource · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_breast_cancer.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
