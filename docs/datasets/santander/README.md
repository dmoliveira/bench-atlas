<img align="right" width="88" alt="" src="symbol.webp">

# Santander Transactions

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/santander/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether an anonymised customer will make a transaction. The competition supplies numerical variables without their business meanings, making it a test of distribution modelling and validation design.

**Steward & edition:** Santander · Kaggle · [Original source](https://www.kaggle.com/competitions/santander-customer-transaction-prediction)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Banking · Classification |
| Scale | 200k train |
| Structure | 200 numerical predictors |
| Split | 200,000 labelled / 200,000 blind |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | Reported • sign-in required |

202 training columns including ID_code and target. Exclude ID_code from features.

## 🔬 How to evaluate

Stratify folds and fit distribution features within each fold.

Remove the identifier. Create count or density features inside each training fold, then apply the learned statistics to validation rows. Using the full test feature distribution changes the setting to a transductive competition experiment.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Logistic regression, LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/santander-customer-transaction-prediction/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
make check-access GROUP=santander
make download ID=santander
make verify ID=santander
```

The Rust downloader keeps the original ZIP in `data/raw/santander/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/santander/santander-customer-transaction-prediction.zip` before running `make download ID=santander`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.

## 📚 Sources and related work

- [Santander Customer Transaction Prediction · leaderboard](https://www.kaggle.com/competitions/santander-customer-transaction-prediction/leaderboard)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
