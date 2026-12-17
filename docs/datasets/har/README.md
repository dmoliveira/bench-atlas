<img align="right" width="88" alt="" src="symbol.webp">

# Human Activity Recognition

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/har/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Recognise walking, stair use and static postures from a waist-mounted Samsung Galaxy S II. Thirty volunteers aged 19–48 wore the phone while researchers recorded accelerometer and gyroscope readings at 50 Hz and labelled the activities from video. Each window spans 128 readings (2.56 seconds) with 50% overlap.

**Steward & edition:** Jorge Reyes-Ortiz, Davide Anguita, Alessandro Ghio, Luca Oneto and Xavier Parra · UCI HAR v1.0 · [Original source](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Wearables · Multiclass |
| Scale | 10.3k windows |
| Structure | 561 features per window |
| Split | 7,352 train / 2,947 test |
| Primary metric | Macro-F1 ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 0 |
| Source evidence | Measured |

21 training and 9 held-out participants. The 561 source columns use 477 distinct names. Atlas prefixes each name with its one-based feature index to keep every column.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**official participant split (train followed by test).** Response: activity (1–6).

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 7352 | 2947 |
| Participants | 21 | 9 |
| 1 · Walking | 1226 | 496 |
| 2 · Walking upstairs | 1073 | 471 |
| 3 · Walking downstairs | 986 | 420 |
| 4 · Sitting | 1286 | 491 |
| 5 · Standing | 1374 | 532 |
| 6 · Lying down | 1407 | 537 |
| CSV bytes | 65207470 | 26153496 |

**Split checks:** 0 shared source row IDs · 0 shared participants · 0 test rows with an identical training row after projection. [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Keep the official participant split.

Use the supplied time- and frequency-domain features. Adjacent windows share measurements, so tune using participant-grouped folds within training. Keep participant IDs out of the predictors. This release has six activities; the later postural-transition dataset is a different task.

### Rust baseline results

We scored all 2,947 windows from nine unseen participants. The primary score pools windows before computing macro-F1. The last column gives each participant equal weight by averaging their six-class macro-F1 scores.

| Model | Macro-F1 ↑ | Accuracy ↑ | Mean per participant ↑ |
|---|---:|---:|---:|
| Training majority | 0.051378 | 0.182219 | 0.051269 |
| Nearest centroid | 0.836953 | 0.845266 | 0.827497 |
| Standardised nearest centroid | 0.813256 | 0.822531 | 0.804150 |
| Standardised ridge (α = 1) | 0.962370 | 0.961656 | 0.959599 |

Standardising the source features reduced the nearest-centroid score. Ridge classified 2,834 windows correctly. Its participant-level macro-F1 ranged from 0.875 to 1.000.

#### Ridge errors by activity

Rows are the true activities. Columns 1–6 are the predictions, in the same order. Of 113 errors, 60 were sitting classified as standing and 19 were the reverse.

| Activity | 1 | 2 | 3 | 4 | 5 | 6 | F1 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 · Walking | 491 | 5 | 0 | 0 | 0 | 0 | 0.983 |
| 2 · Walking upstairs | 11 | 459 | 0 | 1 | 0 | 0 | 0.971 |
| 3 · Walking downstairs | 1 | 8 | 411 | 0 | 0 | 0 | 0.989 |
| 4 · Sitting | 0 | 2 | 0 | 429 | 60 | 0 | 0.913 |
| 5 · Standing | 0 | 0 | 0 | 19 | 513 | 0 | 0.923 |
| 6 · Lying down | 0 | 0 | 0 | 0 | 6 | 531 | 0.994 |

[Anguita et al. (ESANN 2013), Table 4](https://www.esann.org/sites/default/files/proceedings/legacy/es2013-84.pdf) reports 96% accuracy with a Gaussian-kernel SVM tuned by ten-fold cross-validation. From the authors’ confusion matrix we calculated 2840 correct predictions and a macro-F1 of 0.963850. The training budgets differ, and aggregate counts cannot identify which windows the two classifiers got wrong together.

Run `make reproduce ID=har` to check the split hashes and scores against this macos-aarch64 run. [Methods and limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).

**Suggested comparison:** Standardised SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) · 61.01 MB before extraction. Revision: `uci-har-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=har
make download ID=har
make verify ID=har
make prepare ID=har
make reproduce ID=har
```

Cache directory: `data/raw/har/uci-har-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [har.zip](https://archive.ics.uci.edu/static/public/240/human+activity+recognition+using+smartphones.zip) · 61005872 bytes · SHA-256 `c00b803081a5c797cd5e4b83700a9810b38d53d9d84e01917e090e1fdbc81031`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/har/uci-har-v1/`. `make profile ID=har` computes statistics without exporting data.

`train.groups` and `test.groups` align one participant ID per window with the CSVs. Use these files for grouping and diagnostics only.



## 📚 Sources and related work

- [Anguita et al. · A Public Domain Dataset for Human Activity Recognition Using Smartphones (ESANN 2013, Table 4)](https://www.esann.org/sites/default/files/proceedings/legacy/es2013-84.pdf)
- [Related resource · doi.org](https://doi.org/10.24432/C54S4K)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
