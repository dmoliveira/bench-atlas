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
| Source evidence | Published |

21 low-level and 7 derived features. The ZIP contains a gzip CSV. Stream batches in source order.

## 🔬 How to evaluate

Reserve the last 500k observations as in the source study.

Preserve the original row order when streaming. Hold out the final 500,000 events before shuffling training data. Compare low-level, high-level and combined feature sets at matched training budgets.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Histogram boosting. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Direct download** · ≈2.6 GB. Review the [provider's access conditions](https://archive.ics.uci.edu/dataset/280/higgs) before following this recipe.

```sh
mkdir -p data/higgs
curl -fL --retry 3 -o data/higgs/higgs.zip 'https://archive.ics.uci.edu/static/public/280/higgs.zip'
```

## 📚 Sources and related work

- [Baldi et al. · Searching for Exotic Particles in High-Energy Physics with Deep Learning](https://arxiv.org/abs/1402.4735)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
