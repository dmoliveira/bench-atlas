<img align="right" width="88" alt="" src="symbol.webp">

# IEEE-CIS Fraud

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/ieee/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Identify fraudulent e-commerce payments from transaction records with optional device and identity attributes. TransactionDT is a relative time offset.

**Steward & edition:** IEEE Computational Intelligence Society and Vesta · Kaggle · [Original source](https://www.kaggle.com/competitions/ieee-fraud-detection)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Commerce · Classification |
| Scale | 591k train |
| Structure | 394 train transaction columns |
| Split | 590,540 train / 506,691 blind |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | Reported • sign-in required |

144,233 train identity rows. Left join on TransactionID to retain missing identities.

## 🔬 How to evaluate

Join identity data by transaction and reserve future events.

Ensure identity keys do not multiply transactions. Backtest in increasing TransactionDT, and fit card-frequency and historical chargeback features without future records. Report the positive rate for each period.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Time-aware LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/ieee-fraud-detection/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
make check-access GROUP=ieee
make download ID=ieee
make verify ID=ieee
```

The Rust downloader keeps the original ZIP in `data/raw/ieee/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/ieee/ieee-fraud-detection.zip` before running `make download ID=ieee`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.

## 📚 Sources and related work

- [IEEE-CIS · competition solution discussions](https://www.kaggle.com/competitions/ieee-fraud-detection/discussion)
- [Statistics and edition reference · github.com](https://github.com/peyamikenanoglu/ieee-fraud-detection/blob/main/notebooks/dataset_notes.md)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
