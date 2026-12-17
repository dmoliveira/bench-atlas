<img align="right" width="88" alt="" src="symbol.webp">

# AnnThyroid

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/thyroid/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Detect atypical thyroid measurements among predominantly normal records. The ADBench NPZ is a binary outlier task derived from a clinical classification problem.

**Steward & edition:** ADBench maintainers · AnnThyroid variant · [Original source](https://github.com/Minqi824/ADBench)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Anomaly detection |
| Scale | 7,200 |
| Structure | 7,200 examples × 6 features |
| Split | No fixed split in NPZ |
| Primary metric | AP ↑ · higher is better |
| Source evidence | Measured |

534 anomalies (7.42%). Keep y out of the input features. Record the split and contamination protocol.

## 🔬 How to evaluate

Keep labels hidden during unsupervised fitting.

Declare whether unlabelled training data include anomalies. Fit scaling without the test partition. Report the prevalence and average precision for several fixed seeds. This is an anomaly benchmark, not a diagnostic threshold study.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Isolation Forest. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[ADBench · terms and attribution](https://github.com/Minqi824/ADBench) · 66.5 kB before extraction. Revision: `adbench-classical-2`.

From the repository root with Rust and Make:

```sh
make plan ID=thyroid
make download ID=thyroid
make verify ID=thyroid
```

Cache directory: `data/raw/thyroid/adbench-classical-2/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [2_annthyroid.npz](https://raw.githubusercontent.com/Minqi824/ADBench/main/adbench/datasets/Classical/2_annthyroid.npz) · 66547 bytes · SHA-256 `e738f7c58a8740d2c4aac4c71ff49ce5e1d1aa16f44178135fc9c09df05fad1b`



## 📚 Sources and related work

- [Han et al. · ADBench: Anomaly Detection Benchmark](https://arxiv.org/abs/2206.09426)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
