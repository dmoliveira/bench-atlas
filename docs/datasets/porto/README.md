<img align="right" width="88" alt="" src="symbol.webp">

# Porto Seguro

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/porto/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Rank drivers by the likelihood of filing an insurance claim in the following year. Anonymised fields mix binary indicators, categories and continuous quantities.

**Steward & edition:** Porto Seguro · Kaggle · [Original source](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Insurance · Classification |
| Scale | 595k train |
| Structure | 57 features plus id and target |
| Split | 595,212 labelled / 892,816 blind |
| Primary metric | Gini ↑ · higher is better |
| Source evidence | Reported • sign-in required |

Binary claim outcome. Review the -1 missing-value code before encoding.

## 🔬 How to evaluate

Track normalised Gini and handle missing-value codes.

Reserve distinct policy IDs for validation. Inventory the −1 missing code by column before encoding. Use the competition normalised Gini calculation and document tie handling. Ranking quality alone says little about calibration of absolute risk.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
make check-access GROUP=porto
make download ID=porto
make verify ID=porto
```

The Rust downloader keeps the original ZIP in `data/raw/porto/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/porto/porto-seguro-safe-driver-prediction.zip` before running `make download ID=porto`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.

## 📚 Sources and related work

- [Porto Seguro Safe Driver Prediction · leaderboard](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction/leaderboard)
- [Statistics and edition reference · github.com](https://github.com/MSK-237/porto-seguro-safe-driver-prediction)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
