# Human Activity Recognition

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/har/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Recognise walking, stair use and static postures using waist-mounted smartphone accelerometer and gyroscope signals. The supplied feature vectors summarise overlapping 2.56-second windows.

**Steward & edition:** Davide Anguita and collaborators · UCI HAR project · [Original source](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Wearables · Multiclass |
| Scale | 10.3k windows |
| Structure | 561 features per window |
| Split | 7,352 train / 2,947 test |
| Primary metric | Macro-F1 ↑ · higher is better |
| Source evidence | Measured |

30 participants, six activities. Extract the inner UCI HAR Dataset.zip as well.

## 🔬 How to evaluate

Keep the official participant split.

Read subject_train.txt and subject_test.txt and check zero participant overlap. Randomly splitting neighbouring windows would reuse measurements. Distinguish the published feature-vector task from raw-signal modelling.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Standardised SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) · 61.01 MB before extraction. Revision: `uci-har-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=har
make download ID=har
make verify ID=har
```

Cache directory: `data/raw/har/uci-har-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [har.zip](https://archive.ics.uci.edu/static/public/240/human+activity+recognition+using+smartphones.zip) · 61005872 bytes · SHA-256 `c00b803081a5c797cd5e4b83700a9810b38d53d9d84e01917e090e1fdbc81031`



## 📚 Sources and related work

- [Human Activity Recognition Using Smartphones · UCI data record](https://doi.org/10.24432/C54S4K)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
