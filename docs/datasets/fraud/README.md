# Credit Card Fraud

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/fraud/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Detect fraud in two days of European card transactions from September 2013. Most features are anonymised principal components. Time is elapsed seconds and Amount is the transaction amount.

**Steward & edition:** Worldline and the Machine Learning Group at Université libre de Bruxelles · [Original source](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Finance · Classification |
| Scale | 284,807 |
| Structure | 30 predictors including Time and Amount |
| Split | 227,845 train / 56,962 test |
| Primary metric | AP ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 1081 |
| Source evidence | Measured |

492 frauds (0.173%). No exact test matches in training. Compare AP with the held-out prevalence.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

## 🔬 How to evaluate

Chronological holdout with timestamp ties kept together. Estimate rare-event precision.

Sort stably on Time. If the 80% boundary divides a timestamp, move the boundary left to the start of that group. Fit any resampling on training only. At this prevalence a high accuracy can coexist with zero fraud recall.

### Reference results

| Run | Model | Training | Test | AP |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 227845 | 56962 | 0.795105 |
| macOS arm64 | Extra Trees | 227845 | 56962 | 0.795105 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Chronological holdout, first 80% for training subject to the ordering constraints above.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Class-weighted logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Machine Learning Group, Université libre de Bruxelles · Kaggle · terms and attribution](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) · 69.16 MB before extraction. Revision: `mlg-ulb-2013`.

From the repository root with Rust and Make:

```sh
make plan ID=fraud
make download ID=fraud
make verify ID=fraud
```

Cache directory: `data/raw/fraud/mlg-ulb-2013/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [fraud.zip](https://www.kaggle.com/api/v1/datasets/download/mlg-ulb/creditcardfraud) · 69155672 bytes · SHA-256 `a0360ce715992212e9ac72d8ccdca97f4be87dc1fdf2bed011358f7ab409a28a`

For the optional Python reference:

```sh
make setup-reference
make reference ID=fraud
make compare GROUP=fraud
```

The labelled CSV splits and score are written to `out/fraud/`.


## 📚 Sources and related work

- [Dal Pozzolo et al. · Calibrating probability with undersampling for unbalanced classification](https://doi.org/10.1109/SSCI.2015.33)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
