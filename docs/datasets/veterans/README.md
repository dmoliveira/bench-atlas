<img align="right" width="88" alt="" src="symbol.webp">

# Veterans Lung Cancer

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/veterans/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Study time-to-event prediction in a historical treatment trial. Each outcome contains a follow-up duration in days and an indicator of whether the event was observed.

**Steward & edition:** Veterans Administration lung cancer trial · scikit-survival distribution · [Original source](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Survival |
| Scale | 137 |
| Structure | 6 features, event flag and time |
| Split | Proposed 5 folds stratified by event |
| Primary metric | C-index ↑ · higher is better |
| Source evidence | Published |

128 observed events, 9 censored. Small-sample software test only.

## 🔬 How to evaluate

Preserve censoring. Fit encoders inside folds.

Preserve right censoring. Treat shorter event times as higher risk when computing concordance. Report the estimator, comparable-pair count and fold variability. The sample is too small to support individual treatment guidance.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Cox proportional hazards. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Optional Python package** · Bundled with scikit-survival. Review the [provider's access conditions](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) before following this recipe.

```sh
python -m pip install scikit-survival && python -c "from sksurv.datasets import load_veterans_lung_cancer as f; print(f()[0].shape)"
```

## 📚 Sources and related work

- [scikit-survival · Veterans’ Administration Lung Cancer Trial loader](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html)
- [Related resource · github.com](https://github.com/sebp/scikit-survival)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
