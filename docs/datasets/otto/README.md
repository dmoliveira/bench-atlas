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

**Kaggle competition** · Check live file list. Review the [provider's access conditions](https://github.com/otto-de/recsys-dataset) before following this recipe. Use your Kaggle account and check the file list before downloading. Keep labels and competition archives local.

```sh
kaggle competitions files otto-recommender-system --page-size 100
kaggle competitions download otto-recommender-system -p data/otto --unzip
# Alternative research release, separate directory
kaggle datasets download -d otto/recsys-dataset -p data/otto-research --unzip
```

## 📚 Sources and related work

- [OTTO · multi-objective recommender system research release](https://github.com/otto-de/recsys-dataset)
- [Statistics and edition reference · github.com](https://github.com/otto-de/recsys-dataset/blob/main/KAGGLE.md)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/otto-recommender-system)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/otto-recommender-system/writeups/nikhilmishra-6th-place-solution)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
