<img align="right" width="88" alt="" src="symbol.webp">

# OTTO

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/otto/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Recommend products for the remainder of a shopping session. The three event types are clicks, cart additions and orders, each with a distinct ranking target.

**Steward & edition:** OTTO · RecSys and Kaggle · [Original source](https://github.com/otto-de/recsys-dataset)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Commerce · Recommendation |
| Scale | 12M+ sessions |
| Structure | 1,855,603 training items |
| Split | 12,899,779 train / 1,671,803 test sessions |
| Primary metric | Weighted Recall@20 ↑ · higher is better |
| Source evidence | Reported • sign-in required |

216,716,096 training events. The research release has complete sessions. Kaggle hides test suffixes.

## 🔬 How to evaluate

Hold out session suffixes and score clicks, carts and orders.

Recreate prefix and suffix boundaries without placing later interactions into co-visitation counts. Evaluate up to 20 items per type. The competition weights click, cart and order recall by 0.10, 0.30 and 0.60.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Co-visitation + ranker. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition.** Review the [competition rules](https://www.kaggle.com/competitions/otto-recommender-system/rules) in your own account. Configure `KAGGLE_API_TOKEN` [locally](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#kaggle-competitions). Check access to the archive before downloading. If the probe reports a larger size, append the displayed `MAX_MIB` setting to the download command.

```sh
make check-access GROUP=otto
make download ID=otto
make verify ID=otto
```

The Rust downloader keeps the original ZIP in `data/raw/otto/kaggle/`. To import a ZIP you already obtained from Kaggle, put it in `data/otto/otto-recommender-system.zip` before running `make download ID=otto`. The first local receipt records its SHA-256. The verification step rechecks those bytes offline. A successful transfer does not establish a benchmark score or redistribution rights.

## 📚 Sources and related work

- [OTTO · multi-objective recommender system research release](https://github.com/otto-de/recsys-dataset)
- [Statistics and edition reference · github.com](https://github.com/otto-de/recsys-dataset/blob/main/KAGGLE.md)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/otto-recommender-system)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/otto-recommender-system/writeups/nikhilmishra-6th-place-solution)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
