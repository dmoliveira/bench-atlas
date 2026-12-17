<img align="right" width="88" alt="" src="symbol.webp">

# House Prices

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/ames/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate residential sale prices from house, lot and neighbourhood characteristics. The competition is an adapted split of the Ames, Iowa housing study, which covers 2006–2010.

**Steward & edition:** Kaggle House Prices competition · original Ames data by Dean De Cock · [Original source](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Property · Regression |
| Scale | 1,460 |
| Structure | 79 predictors plus Id and SalePrice |
| Split | 1,460 labelled / 1,459 blind |
| Primary metric | Log RMSE ↓ · lower is better |
| Source evidence | Reported • sign-in required |

Atlas uses 1,168 / 292 from train.csv. The blind test is separate.

## 🔬 How to evaluate

Local holdout on labelled train.csv only. Drop Id. Requires competition access.

Validate unique Id values, positive SalePrice and train/test disjointness. Learn encoders on the labelled training subset. Compute RMSE on natural log prices and report the local holdout separately from competition submissions.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Elastic net, CatBoost. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
make check-access GROUP=ames
make download ID=ames
make verify ID=ames
```

The Rust downloader keeps the original ZIP in `data/raw/ames/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/ames/house-prices-advanced-regression-techniques.zip` before running `make download ID=ames`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.

For the optional Python reference, `make ames-train` checks the labelled and blind feature columns, row counts, IDs and positive prices. It saves only the original labelled `train.csv` in `data/ames/`. Run `make reference ID=ames` after [setting up the reference environment](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#6-compare-with-the-python-reference).

## 📚 Sources and related work

- [De Cock · Ames, Iowa: Alternative to the Boston Housing Data](https://jse.amstat.org/v19n3/decock.pdf)
- [Statistics and edition reference · github.com](https://github.com/Rswcf/houseprices_kaggle)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
