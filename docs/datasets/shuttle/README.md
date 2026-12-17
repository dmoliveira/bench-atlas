<img align="right" width="88" alt="" src="symbol.webp">

# Shuttle

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/shuttle/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Detect uncommon operating states from numerical space shuttle measurements. The ADBench edition converts the original multiclass problem to a binary anomaly task.

**Steward & edition:** ADBench maintainers · Statlog Shuttle variant · [Original source](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Aerospace · Anomaly detection |
| Scale | 49,097 |
| Structure | 9 numerical features |
| Split | No predefined split in NPZ |
| Primary metric | AP ↑ · higher is better |
| Source evidence | Measured |

3,511 anomalies (7.15%). Use ADBench binary variant.

## 🔬 How to evaluate

Hide labels while fitting. Repeat across seeds.

Read X and y separately and keep labels out of unsupervised fitting. Fix the contamination policy and check for repeated feature vectors between partitions. Report variation over repeat splits.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Isolation Forest. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[ADBench · terms and attribution](https://github.com/Minqi824/ADBench) · 332.9 kB before extraction. Revision: `adbench-classical-32`.

From the repository root with Rust and Make:

```sh
make plan ID=shuttle
make download ID=shuttle
make verify ID=shuttle
```

Cache directory: `data/raw/shuttle/adbench-classical-32/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [32_shuttle.npz](https://raw.githubusercontent.com/Minqi824/ADBench/main/adbench/datasets/Classical/32_shuttle.npz) · 332929 bytes · SHA-256 `26900b0f6be45d9ddb7a402c9b2f956ceda42d23a8ca4cf4406b8bc1352823d1`



## 📚 Sources and related work

- [ADBench · benchmark data and evaluation code](https://github.com/Minqi824/ADBench)
- [Related resource · arxiv.org](https://arxiv.org/abs/2206.09426)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
