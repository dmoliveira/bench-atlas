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
| Source evidence | Measured |

128 observed events, 9 censored. Small-sample software test only.

## 🔬 How to evaluate

Preserve censoring. Fit encoders inside folds.

Preserve right censoring. Treat shorter event times as higher risk when computing concordance. Report the estimator, comparable-pair count and fold variability. The sample is too small to support individual treatment guidance.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Cox proportional hazards. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[scikit-survival · original Veterans trial ARFF · terms and attribution](https://github.com/sebp/scikit-survival/tree/v0.25.0) · 5.3 kB before extraction. Revision: `sksurv-0.25.0`.

From the repository root with Rust and Make:

```sh
make plan ID=veterans
make download ID=veterans
make verify ID=veterans
```

Cache directory: `data/raw/veterans/sksurv-0.25.0/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [veteran.arff](https://raw.githubusercontent.com/sebp/scikit-survival/d45d9e839abceb4edda4d1afbf32f37dd49dc4f2/sksurv/datasets/data/veteran.arff) · 5260 bytes · SHA-256 `71dbc9e235f3cc2ed10b3a254e39f985c092346d1c845736ed21b13fbe263456`



## 📚 Sources and related work

- [scikit-survival · Veterans’ Administration Lung Cancer Trial loader](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html)
- [Related resource · github.com](https://github.com/sebp/scikit-survival)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
