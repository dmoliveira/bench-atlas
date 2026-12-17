<img align="right" width="88" alt="" src="symbol.webp">

# HIGGS

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/higgs/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Separate simulated particle-physics signal events from background using measured kinematics and derived physical quantities. These rows are simulations.

**Steward & edition:** Pierre Baldi, Peter Sadowski and Daniel Whiteson · UCI Machine Learning Repository · [Original source](https://archive.ics.uci.edu/dataset/280/higgs)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Physics · Classification |
| Scale | 11M rows |
| Structure | 28 predictors plus label |
| Split | 10,500,000 train / 500,000 test |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | File manifest checked |

21 low-level and 7 derived features. Download the original gzip CSV directly and stream batches in source order.

## 🔬 How to evaluate

Reserve the last 500k observations as in the source study.

Preserve the original row order when streaming. Hold out the final 500,000 events before shuffling training data. Compare low-level, high-level and combined feature sets at matched training budgets.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Histogram boosting. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/280/higgs) · 2.82 GB before extraction. Revision: `uci-280-csv-gz`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 262.1 kB

First 1,000 training rows in source order, no header. The label is followed by 28 features. This prefix is for testing CSV readers, not estimating accuracy.

```sh
make sample ID=higgs
make verify-sample ID=higgs
```

Sample directory: `data/samples/higgs/uci-280-csv-gz/first-1000/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 2.82 GB

From the repository root with Rust and Make:

```sh
make plan ID=higgs
make download ID=higgs MAX_MIB=2686
make verify ID=higgs
```

Cache directory: `data/raw/higgs/uci-280-csv-gz/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [HIGGS.csv.gz](https://archive.ics.uci.edu/ml/machine-learning-databases/00280/HIGGS.csv.gz) · 2816407858 bytes · SHA-256 `ea302c18164d4e3d916a1e2e83a9a8d07069fa6ebc7771e4c0540d54e593b698`

**Integrity check:** TensorFlow Datasets publishes the length and SHA-256 of the original UCI gzip stream. The UCI wrapper ZIP has a different digest. [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/url_checksums/higgs.txt).



## 📚 Sources and related work

- [Baldi et al. · Searching for Exotic Particles in High-Energy Physics with Deep Learning](https://arxiv.org/abs/1402.4735)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
