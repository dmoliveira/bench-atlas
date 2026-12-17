# 📦 Dataset downloads, splits and statistics

[Quickstart](START_HERE.md) · [All reports](DATASETS.md) · [Evaluation](BENCHMARKS.md) · [Manifest](docs/manifest.json)

All 50 entries have Rust acquisition commands. 41 have public SHA-256 pins, 8 use Kaggle competition access and one uses a licensed Microsoft download. Run `make plan ID=bike` before `make download ID=bike`, then `make verify ID=bike`. The default cap is 128 MiB per workload. Sizes exclude dependencies, extraction and prepared data. Each report describes the selected edition or subset.

Use `make prepare ID=bike` for local CSVs, schema and ordered split IDs. There are [12 native profiles](docs/profiles.json) and [5 workloads with Rust baselines](docs/rust-results.json).

Run `make inventory ID=imdb` to count classes and detect exact input matches before preprocessing. [4 source inventories](docs/source-inventories.json) cover text and vision archives.

## Small downloads

`make plan-sample ID=all` lists the [development samples](START_HERE.md#small-downloads). Use `make sample ID=higgs` and `make verify-sample ID=higgs` for the smallest. Full downloads and samples are verified separately.

| Dataset | Input | Contents |
|---|---:|---|
| [HIGGS](docs/datasets/higgs/) · `higgs` | 262.1 kB | First 1,000 training rows in source order, no header. The label is followed by 28 features. This prefix is for testing CSV readers, not estimating accuracy. |
| [RelBench Amazon](docs/datasets/rel/) · `rel` | 24.68 MB | Both manifests and the three official churn task tables. Use these to inspect temporal cutoffs and partitions. Building historical features requires the separate database tables. |
| [Camelyon17](docs/datasets/cam/) · `cam` | 4.19 MB | The complete metadata.csv for 455,954 labelled patches. Inspect split assignments and hospital groups without fetching the images. |
| [Speech Commands](docs/datasets/speech/) · `speech` | 112.56 MB | The original v0.02 test archive only. Use it to check audio decoding. Keep held-out examples out of fitting and tuning. |
| [MVTec AD](docs/datasets/mvtec/) · `mvtec` | 2.10 MB | One broken_large test image (000.png), its segmentation mask, readme and licence. For non-commercial reader checks only; exclude this test image from training. |
| [COCO 2017](docs/datasets/coco/) · `coco` | 6.53 MB | Only instances_val2017.json: 36,781 annotations for 5,000 validation images and 80 categories. No images or training annotations. |

## Account and provider access

`make access` lists all 50 entries in rank order. `make check-access GROUP=kaggle` checks the eight competition downloads with a [local token](START_HERE.md#kaggle-competitions). Check the rules for each competition in your account. A token alone does not grant permission. The first download records a local SHA-256 after checking the archive; `make verify ID=ames` checks it offline. Keep the original ZIP, credentials and blind test data private.

`make check-access GROUP=all` probes each endpoint in order. `make download-all` continues past blocked entries and returns a failure if any were missed. For larger archives use the indicated `MAX_MIB` for that ID. `make verify ID=all` requires all 50 editions locally.

For [MSLR-WEB10K](START_HERE.md#microsoft-research), review the Microsoft licence. Use an authorised OneDrive download URL in `MSLR_WEB10K_URL` or place the original ZIP in `data/mslr/MSLR-WEB10K.zip`.

## How to read the evidence

**Measured** means a local file or table was inspected. **Header checked** and **File manifest checked** refer to provider metadata. A registry pin uses an upstream hash and size. 35 of the 41 pinned editions have also passed full local hash checks. The 9 original score records are available in [results.json](docs/results.json).

## 1 · [Breast Cancer Wisconsin](docs/datasets/cancer/) (`cancer`)

[Source](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) · [Statistics](docs/datasets/cancer/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 51.3 kB
- **Structure:** 30 numeric features
- **Split:** 455 train / 114 test
- **Summary:** 212 malignant (37.26%), 357 benign. Atlas treats malignant as 1.
- **Evaluation:** ROC-AUC ↑ · Stratified split. Malignant is positive. Check probability estimates.

```sh
make plan ID=cancer
make download ID=cancer
make verify ID=cancer
make prepare ID=cancer
```

## 2 · [California Housing](docs/datasets/housing/) (`housing`)

[Source](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) · [Statistics](docs/datasets/housing/stats.json) · Measured

- **Access:** Aurélien Géron · Hands-On Machine Learning · Rust · 1.42 MB
- **Structure:** 9 features including ocean proximity
- **Split:** 16,512 train / 4,128 test
- **Summary:** Target mean US$206,855.82. Range US$14,999 to US$500,001. Missing bedrooms in 207 rows.
- **Evaluation:** RMSE ↓ · Random split. Géron edition with ocean proximity and missing bedrooms. Predict US dollars.

```sh
make plan ID=housing
make download ID=housing
make verify ID=housing
make prepare ID=housing
```

## 3 · [Concrete Strength](docs/datasets/concrete/) (`concrete`)

[Source](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) · [Statistics](docs/datasets/concrete/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 34.4 kB
- **Structure:** 8 numeric features
- **Split:** 824 train / 206 test
- **Summary:** Mean 35.82 MPa. Range 2.33 to 82.60. Six test rows also occur in training. Report a separate grouped split by mix for robustness.
- **Evaluation:** RMSE ↓ · Random split. Predict compressive strength in MPa from mix and age.

```sh
make plan ID=concrete
make download ID=concrete
make verify ID=concrete
make prepare ID=concrete
```

## 4 · [Bank Marketing](docs/datasets/bank/) (`bank`)

[Source](https://archive.ics.uci.edu/dataset/222/bank+marketing) · [Statistics](docs/datasets/bank/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 1.02 MB
- **Structure:** 15 features after removing duration
- **Split:** 36,168 train / 9,043 test
- **Summary:** 5,289 subscriptions (11.70%). Five exact test matches in training. The string unknown is a category.
- **Evaluation:** AP ↑ · Stratified split. Exclude call duration because it is unknown before a call.

```sh
make plan ID=bank
make download ID=bank
make verify ID=bank
make prepare ID=bank
```

## 5 · [Forest CoverType](docs/datasets/cover/) (`cover`)

[Source](https://archive.ics.uci.edu/dataset/31/covertype) · [Statistics](docs/datasets/cover/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 11.25 MB
- **Structure:** 54 predictors, 7 classes
- **Split:** 464,809 train / 116,203 test
- **Summary:** Smallest class 2,747, largest 283,301. Inspect macro-F1 as well as accuracy.
- **Evaluation:** Accuracy ↑ · Stratified split across seven cover types. Measure tree throughput.

```sh
make plan ID=cover
make download ID=cover
make verify ID=cover
make prepare ID=cover
```

## 6 · [Credit Card Fraud](docs/datasets/fraud/) (`fraud`)

[Source](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) · [Statistics](docs/datasets/fraud/stats.json) · Measured

- **Access:** Machine Learning Group, Université libre de Bruxelles · Kaggle · Rust · 69.16 MB
- **Structure:** 30 predictors including Time and Amount
- **Split:** 227,845 train / 56,962 test
- **Summary:** 492 frauds (0.173%). No exact test matches in training. Compare AP with the held-out prevalence.
- **Evaluation:** AP ↑ · Chronological holdout with timestamp ties kept together. Estimate rare-event precision.

```sh
make plan ID=fraud
make download ID=fraud
make verify ID=fraud
make prepare ID=fraud
```

## 7 · [Fashion-MNIST](docs/datasets/fashion/) (`fashion`)

[Source](https://github.com/zalandoresearch/fashion-mnist) · [Statistics](docs/datasets/fashion/stats.json) · Measured

- **Access:** Zalando Research · Rust · 30.88 MB
- **Structure:** 28 × 28 greyscale, 10 classes
- **Split:** 60,000 train / 10,000 test
- **Summary:** 7,000 images per class overall. Keep the official train and test archives separate.
- **Evaluation:** Accuracy ↑ · Official 60k / 10k split. Use 784 raw pixels per image.

```sh
make plan ID=fashion
make download ID=fashion
make verify ID=fashion
make prepare ID=fashion
```

## 8 · [MovieLens 100K](docs/datasets/movies/) (`movies`)

[Source](https://grouplens.org/datasets/movielens/100k/) · [Statistics](docs/datasets/movies/stats.json) · Measured

- **Access:** GroupLens Research, University of Minnesota · Rust · 4.92 MB
- **Structure:** 943 users, 1,682 films
- **Split:** 80,000 train / 20,000 test
- **Summary:** 100,000 ratings from 1 to 5. About 6.30% of the user–film matrix is observed.
- **Evaluation:** RMSE ↓ · Official u1 split. Predict explicit ratings using training item means.

```sh
make plan ID=movies
make download ID=movies
make verify ID=movies
make prepare ID=movies
make reproduce ID=movies
```

## 9 · [Bike Sharing](docs/datasets/bike/) (`bike`)

[Source](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) · [Statistics](docs/datasets/bike/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 280.0 kB
- **Structure:** 7 calendar features
- **Split:** 13,903 train / 3,476 test
- **Summary:** Mean 189.46 hires per hour. Range 1 to 977. Fifteen test rows match training after calendar projection.
- **Evaluation:** MAE ↓ · Time order. Calendar features only. Exclude realised weather and component counts.

```sh
make plan ID=bike
make download ID=bike
make verify ID=bike
make prepare ID=bike
```

## 10 · [House Prices](docs/datasets/ames/) (`ames`)

[Source](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data) · [Statistics](docs/datasets/ames/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 79 predictors plus Id and SalePrice
- **Split:** 1,460 labelled / 1,459 blind
- **Summary:** Atlas uses 1,168 / 292 from train.csv. The blind test is separate.
- **Evaluation:** Log RMSE ↓ · Local holdout on labelled train.csv only. Drop Id. Requires competition access.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/rules) · `KAGGLE_API_TOKEN`
- **Optional reference export:** `make ames-train` checks both partitions and saves only the labelled `train.csv` for the [Python reference](START_HERE.md#kaggle-competitions).

```sh
make check-access GROUP=ames
make download ID=ames
make verify ID=ames
```

## 11 · [Home Credit Default Risk](docs/datasets/credit/) (`credit`)

[Source](https://www.kaggle.com/competitions/home-credit-default-risk) · [Statistics](docs/datasets/credit/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 122 columns in application_train.csv
- **Split:** 307,511 labelled / 48,744 blind
- **Summary:** 24,825 positives (8.07%). Count applicants separately from their bureau and loan histories.
- **Evaluation:** ROC-AUC ↑ · Split by applicant before joining credit histories.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/home-credit-default-risk/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=credit
make download ID=credit
make verify ID=credit
```

## 12 · [Rossmann Store Sales](docs/datasets/rossmann/) (`rossmann`)

[Source](https://www.kaggle.com/competitions/rossmann-store-sales) · [Statistics](docs/datasets/rossmann/stats.json) · Measured • sign-in required

- **Access:** Kaggle competition · 7.33 MB ZIP at inspection
- **Structure:** 1,115 stores, daily sales
- **Split:** 1,017,209 train / 41,088 blind
- **Summary:** The checked archive contains 1,115 rows of store metadata, nine training columns and eight blind-test columns. Join store.csv by Store. Customers is absent at forecast time. Hold back the last six weeks.
- **Evaluation:** RMSPE ↓ · Backtest the final six weeks. Exclude zero sales when scoring.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/rossmann-store-sales/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=rossmann
make download ID=rossmann
make verify ID=rossmann
```

## 13 · [MSLR-WEB10K](docs/datasets/mslr/) (`mslr`)

[Source](https://www.microsoft.com/en-us/research/project/mslr/) · [Statistics](docs/datasets/mslr/stats.json) · Published

- **Access:** Microsoft • licensed download · ≈1.2 GB
- **Structure:** 136 features per query–URL pair
- **Split:** Five folds with train / validation / test
- **Summary:** 1,200,192 pairs, 10,000 queries, grades 0 to 4. Do not concatenate folds.
- **Evaluation:** NDCG@10 ↑ · Use provided folds and keep each query intact.

```sh
make access GROUP=mslr
make download ID=mslr MAX_MIB=1536
make verify ID=mslr
```

## 14 · [IEEE-CIS Fraud](docs/datasets/ieee/) (`ieee`)

[Source](https://www.kaggle.com/competitions/ieee-fraud-detection) · [Statistics](docs/datasets/ieee/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 394 train transaction columns
- **Split:** 590,540 train / 506,691 blind
- **Summary:** 144,233 train identity rows. Left join on TransactionID to retain missing identities.
- **Evaluation:** ROC-AUC ↑ · Join identity data by transaction and reserve future events.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/ieee-fraud-detection/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=ieee
make download ID=ieee
make verify ID=ieee
```

## 15 · [20 Newsgroups](docs/datasets/news/) (`news`)

[Source](https://scikit-learn.org/stable/datasets/real_world.html#the-20-newsgroups-text-dataset) · [Statistics](docs/datasets/news/stats.json) · Measured

- **Access:** 20 Newsgroups · Jason Rennie, MIT CSAIL · Rust · 14.46 MB
- **Structure:** 18,846 documents, 20 topics
- **Split:** 11,314 train / 7,532 test
- **Summary:** The by-date archive contains 18,846 nonempty posts, 35,855,003 bytes before cleaning. Training topics have 377–600 posts each; test topics have 251–399. Fit TF-IDF on the cleaned training posts only.
- **Evaluation:** Macro-F1 ↑ · Use official split and strip headers, footers and quotes.

```sh
make plan ID=news
make download ID=news
make verify ID=news
make inventory ID=news
make prepare ID=news
make reproduce ID=news
```

## 16 · [Santander Transactions](docs/datasets/santander/) (`santander`)

[Source](https://www.kaggle.com/competitions/santander-customer-transaction-prediction) · [Statistics](docs/datasets/santander/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 200 numerical predictors
- **Split:** 200,000 labelled / 200,000 blind
- **Summary:** 202 training columns including ID_code and target. Exclude ID_code from features.
- **Evaluation:** ROC-AUC ↑ · Stratify folds and fit distribution features within each fold.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/santander-customer-transaction-prediction/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=santander
make download ID=santander
make verify ID=santander
```

## 17 · [Porto Seguro](docs/datasets/porto/) (`porto`)

[Source](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction) · [Statistics](docs/datasets/porto/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 57 features plus id and target
- **Split:** 595,212 labelled / 892,816 blind
- **Summary:** Binary claim outcome. Review the -1 missing-value code before encoding.
- **Evaluation:** Gini ↑ · Track normalised Gini and handle missing-value codes.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=porto
make download ID=porto
make verify ID=porto
```

## 18 · [Human Activity Recognition](docs/datasets/har/) (`har`)

[Source](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) · [Statistics](docs/datasets/har/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 61.01 MB
- **Structure:** 561 features per window
- **Split:** 7,352 train / 2,947 test
- **Summary:** 21 training and 9 held-out participants. The 561 source columns use 477 distinct names. Atlas prefixes each name with its one-based feature index to keep every column.
- **Evaluation:** Macro-F1 ↑ · Keep the official participant split.

```sh
make plan ID=har
make download ID=har
make verify ID=har
make prepare ID=har
make reproduce ID=har
```

## 19 · [IMDb Reviews](docs/datasets/imdb/) (`imdb`)

[Source](https://ai.stanford.edu/~amaas/data/sentiment/) · [Statistics](docs/datasets/imdb/stats.json) · Measured

- **Access:** Andrew Maas and collaborators · Stanford AI Lab · Rust · 84.13 MB
- **Structure:** 50,000 labelled reviews, binary
- **Split:** 25,000 train / 25,000 test
- **Summary:** Each labelled split has 12,500 positive and 12,500 negative reviews. The separate unlabelled corpus contains 50,000 more. Across all three partitions, 98,469 raw review texts are distinct.
- **Evaluation:** Accuracy ↑ · Use the supplied split. Fit vocabulary on training reviews.

```sh
make plan ID=imdb
make download ID=imdb
make verify ID=imdb
make inventory ID=imdb
make prepare ID=imdb
make reproduce ID=imdb
```

## 20 · [CIFAR-10](docs/datasets/cifar/) (`cifar`)

[Source](https://www.cs.toronto.edu/~kriz/cifar.html) · [Statistics](docs/datasets/cifar/stats.json) · Measured

- **Access:** Alex Krizhevsky, Vinod Nair and Geoffrey Hinton · University of Toronto · Rust · 170.05 MB
- **Structure:** 32 × 32 RGB, 10 classes
- **Split:** 50,000 train / 10,000 test
- **Summary:** The binary archive stores one class byte and 3,072 pixel bytes per image. The red, green and blue planes each contain 1,024 row-major values. Each class has 5,000 training and 1,000 test images.
- **Evaluation:** Accuracy ↑ · Separate raw pixels and pretrained embeddings in reports.

```sh
make plan ID=cifar
make download ID=cifar MAX_MIB=163
make verify ID=cifar
make inventory ID=cifar
```

## 21 · [HIGGS](docs/datasets/higgs/) (`higgs`)

[Source](https://archive.ics.uci.edu/dataset/280/higgs) · [Statistics](docs/datasets/higgs/stats.json) · File manifest checked

- **Access:** UCI Machine Learning Repository · Rust · 2.82 GB · registry pin
- **Structure:** 28 predictors plus label
- **Split:** 10,500,000 train / 500,000 test
- **Summary:** 21 low-level and 7 derived features. Download the original gzip CSV directly and stream batches in source order.
- **Evaluation:** ROC-AUC ↑ · Reserve the last 500k observations as in the source study.

```sh
make plan ID=higgs
make download ID=higgs MAX_MIB=2686
make verify ID=higgs
```

## 22 · [M5 Forecasting](docs/datasets/m5/) (`m5`)

[Source](https://github.com/Mcompetitions/M5-methods) · [Statistics](docs/datasets/m5/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 3,049 products × 10 stores
- **Split:** 1,913 days + 28 validation + 28 evaluation
- **Summary:** 30,490 bottom series, 42,840 including aggregates. The evaluation training file contains 1,941 days. See source for the organisers’ Dataset folder and scoring code.
- **Evaluation:** WRMSSE ↓ · Use the official hierarchy, weights and 28-day horizon.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/m5-forecasting-accuracy/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=m5
make download ID=m5
make verify ID=m5
```

## 23 · [OTTO](docs/datasets/otto/) (`otto`)

[Source](https://github.com/otto-de/recsys-dataset) · [Statistics](docs/datasets/otto/stats.json) · Reported • sign-in required

- **Access:** Kaggle competition · Check live file list
- **Structure:** 1,855,603 training items
- **Split:** 12,899,779 train / 1,671,803 test sessions
- **Summary:** 216,716,096 training events. The research release has complete sessions. Kaggle hides test suffixes.
- **Evaluation:** Weighted Recall@20 ↑ · Hold out session suffixes and score clicks, carts and orders.
- **Account:** [Competition rules](https://www.kaggle.com/competitions/otto-recommender-system/rules) · `KAGGLE_API_TOKEN`

```sh
make check-access GROUP=otto
make download ID=otto
make verify ID=otto
```

## 24 · [Digits](docs/datasets/digits/) (`digits`)

[Source](https://archive.ics.uci.edu/dataset/80/optical+recognition+of+handwritten+digits) · [Statistics](docs/datasets/digits/stats.json) · Measured

- **Access:** scikit-learn 1.8.0 · UCI optical digit recognition test set · Rust · 57.5 kB
- **Structure:** 1,797 images × 64 features
- **Split:** Full set for clustering
- **Summary:** The 8 × 8 images contain integer intensities from 0 to 16. Of 115,008 pixel values, 56,272 are zero (48.93%). Each label occurs 174–183 times. Column 65 is reserved for scoring.
- **Evaluation:** ARI ↑ · Use labels only for scoring. Repeat clustering across seeds.

```sh
make plan ID=digits
make download ID=digits
make verify ID=digits
make inventory ID=digits
make reproduce ID=digits
```

## 25 · [AnnThyroid](docs/datasets/thyroid/) (`thyroid`)

[Source](https://github.com/Minqi824/ADBench) · [Statistics](docs/datasets/thyroid/stats.json) · Measured

- **Access:** ADBench · Rust · 66.5 kB
- **Structure:** 7,200 examples × 6 features
- **Split:** No fixed split in NPZ
- **Summary:** 534 anomalies (7.42%). Keep y out of the input features. Record the split and contamination protocol.
- **Evaluation:** AP ↑ · Keep labels hidden during unsupervised fitting.

```sh
make plan ID=thyroid
make download ID=thyroid
make verify ID=thyroid
```

## 26 · [ECG5000](docs/datasets/ecg/) (`ecg`)

[Source](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) · [Statistics](docs/datasets/ecg/stats.json) · Measured

- **Access:** Time Series Classification Archive · Rust · 10.61 MB
- **Structure:** 140 time steps per beat
- **Split:** 500 train / 4,500 test
- **Summary:** Five classes. Each TXT row starts with the label. The archive has multiple formats of the same beats.
- **Evaluation:** Macro-F1 ↑ · Preserve supplied split and report per-class recall.

```sh
make plan ID=ecg
make download ID=ecg
make verify ID=ecg
```

## 27 · [OGBG-MolHIV](docs/datasets/mol/) (`mol`)

[Source](https://ogb.stanford.edu/docs/graphprop/) · [Statistics](docs/datasets/mol/stats.json) · Measured

- **Access:** Open Graph Benchmark · Rust · 2.06 MB
- **Structure:** 41,127 molecular graphs
- **Split:** 32,901 train / 4,113 valid / 4,113 test
- **Summary:** 1,443 positives (3.51%). Keep the three scaffold index files intact.
- **Evaluation:** ROC-AUC ↑ · Use the scaffold split. Compare fingerprint and graph models separately.

```sh
make plan ID=mol
make download ID=mol
make verify ID=mol
```

## 28 · [RelBench Amazon](docs/datasets/rel/) (`rel`)

[Source](https://github.com/stanford-star/relbench) · [Statistics](docs/datasets/rel/stats.json) · File manifest checked

- **Access:** Stanford STAR Lab · RelBench · Rust · 7.46 GB · registry pin
- **Structure:** 3 tables, about 15M rows in total
- **Split:** Task-specific temporal tables
- **Summary:** Seven tasks. Churn means no reviews in the next 91 days for a previously active customer. The three Parquet tables total 7,435,026,130 bytes. Churn splits add 24,681,339 bytes.
- **Evaluation:** ROC-AUC ↑ · Begin with user churn and enforce point-in-time joins.

```sh
make plan ID=rel
make download ID=rel MAX_MIB=7115
make verify ID=rel
```

## 29 · [Amazon Reviews 2023](docs/datasets/amazon/) (`amazon`)

[Source](https://amazon-reviews-2023.github.io/) · [Statistics](docs/datasets/amazon/stats.json) · Measured

- **Access:** McAuley Lab · UC San Diego · Rust · 94.44 MB
- **Structure:** 571.54M reviews across 33 categories
- **Split:** Choose temporal splits by category
- **Summary:** Full release spans May 1996 to September 2023. The selected All_Beauty subset has 701,528 JSON lines.
- **Evaluation:** NDCG@10 ↑ · Start with one category and freeze time cut-offs and candidate sets.

```sh
make plan ID=amazon
make download ID=amazon
make verify ID=amazon
```

## 30 · [Camelyon17](docs/datasets/cam/) (`cam`)

[Source](https://wilds.stanford.edu/leaderboard/) · [Statistics](docs/datasets/cam/stats.json) · File manifest checked

- **Access:** WILDS · Camelyon17 · Rust · 10.66 GB · registry pin
- **Structure:** 455,954 patches of 96 × 96 pixels
- **Split:** 302,436 train / 33,560 ID validation / 34,904 OOD validation / 85,054 test
- **Summary:** Five hospitals. Report out-of-distribution test accuracy separately from in-distribution validation.
- **Evaluation:** OOD accuracy ↑ · Evaluate on held-out hospitals. Declare pretraining.

```sh
make plan ID=cam
make download ID=cam MAX_MIB=10166
make verify ID=cam
```

## 31 · [RCV1-v2](docs/datasets/rcv1/) (`rcv1`)

[Source](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) · [Statistics](docs/datasets/rcv1/stats.json) · File manifest checked

- **Access:** Reuters RCV1-v2 · scikit-learn Figshare mirror · Rust · 655.07 MB
- **Structure:** 47,236 sparse predictors, 103 topics
- **Split:** 23,149 train / 781,265 test
- **Summary:** One document may have multiple labels. Add macro-F1 for rare topics.
- **Evaluation:** Micro-F1 ↑ · Tune thresholds on training folds. Never densify.

```sh
make plan ID=rcv1
make download ID=rcv1 MAX_MIB=625
make verify ID=rcv1
```

## 32 · [Energy Efficiency](docs/datasets/energy/) (`energy`)

[Source](https://archive.ics.uci.edu/dataset/242/energy+efficiency) · [Statistics](docs/datasets/energy/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 76.3 kB
- **Structure:** 8 features and 2 responses
- **Split:** Proposed 5 grouped folds
- **Summary:** Heating and cooling loads. Remove empty spreadsheet padding only.
- **Evaluation:** Per-target RMSE ↓ · Group by building geometry. Preserve both outputs.

```sh
make plan ID=energy
make download ID=energy
make verify ID=energy
```

## 33 · [SIFT1M](docs/datasets/sift/) (`sift`)

[Source](https://ann-benchmarks.com/) · [Statistics](docs/datasets/sift/stats.json) · Measured

- **Access:** ANN-Benchmarks · SIFT1M · Rust · 525.13 MB
- **Structure:** 128 dimensions
- **Split:** 1M base / 10,000 queries
- **Summary:** Use the HDF5 train, test, neighbors and distances arrays. Tune search depth separately.
- **Evaluation:** Recall@10 ↑ · Use Euclidean distance and provided exact neighbours. Record QPS and index bytes.

```sh
make plan ID=sift
make download ID=sift MAX_MIB=501
make verify ID=sift
```

## 34 · [Electricity](docs/datasets/electricity/) (`electricity`)

[Source](https://www.openml.org/d/151) · [Statistics](docs/datasets/electricity/stats.json) · Measured

- **Access:** OpenML · dataset 151 · Rust · 3.09 MB
- **Structure:** 8 inputs and binary price movement
- **Split:** Proposed 1,000 warm-up / 44,312 streamed
- **Summary:** NSW electricity market. Compare with persistence. Record drift recovery in a 1,000-row rolling window.
- **Evaluation:** Rolling accuracy ↑ · Preserve row order. Predict before updating each time.

```sh
make plan ID=electricity
make download ID=electricity
make verify ID=electricity
```

## 35 · [Adult Census Income](docs/datasets/adult/) (`adult`)

[Source](https://archive.ics.uci.edu/dataset/2/adult) · [Statistics](docs/datasets/adult/stats.json) · Measured

- **Access:** UCI Machine Learning Repository · Rust · 620.2 kB
- **Structure:** 14 inputs, two income bands
- **Split:** 32,561 train / 16,281 test
- **Summary:** Ignore test preamble, remove trailing label periods and trim whitespace. Treat ? as missing.
- **Evaluation:** ROC-AUC ↑ · Report calibration and subgroup error rates with counts. Avoid individual decisions.

```sh
make plan ID=adult
make download ID=adult
make verify ID=adult
```

## 36 · [GloVe-100](docs/datasets/glove/) (`glove`)

[Source](https://ann-benchmarks.com/) · [Statistics](docs/datasets/glove/stats.json) · Measured

- **Access:** ANN-Benchmarks · GloVe-100 · Rust · 485.41 MB
- **Structure:** 100 dimensions
- **Split:** 1,183,514 base / 10,000 queries
- **Summary:** The ANN edition reserves queries from the vocabulary. Handle zero norms explicitly.
- **Evaluation:** Recall@10 ↑ · Use angular distance and supplied ground truth. Record QPS and build time.

```sh
make plan ID=glove
make download ID=glove MAX_MIB=463
make verify ID=glove
```

## 37 · [Shuttle](docs/datasets/shuttle/) (`shuttle`)

[Source](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets) · [Statistics](docs/datasets/shuttle/stats.json) · Measured

- **Access:** ADBench · Rust · 332.9 kB
- **Structure:** 9 numerical features
- **Split:** No predefined split in NPZ
- **Summary:** 3,511 anomalies (7.15%). Use ADBench binary variant.
- **Evaluation:** AP ↑ · Hide labels while fitting. Repeat across seeds.

```sh
make plan ID=shuttle
make download ID=shuttle
make verify ID=shuttle
```

## 38 · [Veterans Lung Cancer](docs/datasets/veterans/) (`veterans`)

[Source](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) · [Statistics](docs/datasets/veterans/stats.json) · Measured

- **Access:** scikit-survival · original Veterans trial ARFF · Rust · 5.3 kB
- **Structure:** 6 features, event flag and time
- **Split:** Proposed 5 folds stratified by event
- **Summary:** 128 observed events, 9 censored. Small-sample software test only.
- **Evaluation:** C-index ↑ · Preserve censoring. Fit encoders inside folds.

```sh
make plan ID=veterans
make download ID=veterans
make verify ID=veterans
```

## 39 · [MNIST](docs/datasets/mnist/) (`mnist`)

[Source](https://www.openml.org/d/554) · [Statistics](docs/datasets/mnist/stats.json) · Measured

- **Access:** OpenML · dataset 554 · Rust · 127.89 MB
- **Structure:** 784 pixels, ten digits
- **Split:** First 60,000 train / last 10,000 test
- **Summary:** Compare cluster assignments with and without PCA. Record reconstruction error and runtime.
- **Evaluation:** ARI ↑ · Fit PCA and clustering on training only. Use labels solely for scoring.

```sh
make plan ID=mnist
make download ID=mnist
make verify ID=mnist
```

## 40 · [Criteo Uplift v2.1](docs/datasets/uplift/) (`uplift`)

[Source](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) · [Statistics](docs/datasets/uplift/stats.json) · File manifest checked

- **Access:** Criteo AI Lab · Hugging Face · Rust · 311.42 MB
- **Structure:** 12 covariates, treatment, exposure, visit, conversion
- **Split:** Proposed 80/10/10
- **Summary:** Use corrected version. Reject 25,309,483-row release. Treatment ~85%, conversion ~0.292%. Record uplift normalisation.
- **Evaluation:** AUUC ↑ · Exclude exposure from inputs. Stratify by assignment and outcome.

```sh
make plan ID=uplift
make download ID=uplift MAX_MIB=297
make verify ID=uplift
```

## 41 · [NYC Yellow Taxi](docs/datasets/taxi/) (`taxi`)

[Source](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) · [Statistics](docs/datasets/taxi/stats.json) · Measured

- **Access:** New York City Taxi and Limousine Commission · Rust · 49.96 MB
- **Structure:** 19 raw columns
- **Split:** January 2024, proposed last 7 days held out
- **Summary:** 260 distinct pickup IDs before cleaning. Filter out-of-month and invalid trips. Report exclusions. Use a time embargo for trips crossing cut-off.
- **Evaluation:** MAE ↓ · Predict duration at pickup. Remove drop-off time and all post-trip values from features.

```sh
make plan ID=taxi
make download ID=taxi
make verify ID=taxi
```

## 42 · [Olist](docs/datasets/olist/) (`olist`)

[Source](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) · [Statistics](docs/datasets/olist/stats.json) · Measured

- **Access:** Olist · Kaggle · Rust · 44.72 MB
- **Structure:** 9 CSV tables, 112,650 order items
- **Split:** Proposed time-based 80/10/10
- **Summary:** Aggregate items and payments before joining orders. Check customer_unique_id. Handle undelivered orders separately.
- **Evaluation:** AP ↑ · Predict late delivery at purchase. Use known-at-order features and completed historical labels only.

```sh
make plan ID=olist
make download ID=olist
make verify ID=olist
```

## 43 · [RetailRocket](docs/datasets/rocket/) (`rocket`)

[Source](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) · [Statistics](docs/datasets/rocket/stats.json) · Measured

- **Access:** Retail Rocket · Kaggle · Rust · 304.72 MB
- **Structure:** 4 CSVs covering events, categories and item properties
- **Split:** Proposed last 14 days test, preceding 14 validation
- **Summary:** Views, add-to-cart and transactions. Report purchase-only results separately. No future catalogue data.
- **Evaluation:** Recall@20 ↑ · Use time-aware item properties and a fixed candidate universe.

```sh
make plan ID=rocket
make download ID=rocket MAX_MIB=291
make verify ID=rocket
```

## 44 · [BEIR / SciFact](docs/datasets/beir/) (`beir`)

[Source](https://github.com/beir-cellar/beir) · [Statistics](docs/datasets/beir/stats.json) · Measured

- **Access:** BEIR · UKP Lab, TU Darmstadt · Rust · 2.82 MB
- **Structure:** 1,109 queries in total
- **Split:** 809 train / 300 test queries
- **Summary:** SciFact starter subset only. Rank against all abstracts. Do not report as an aggregate BEIR score.
- **Evaluation:** NDCG@10 ↑ · Use matching query IDs from qrels. Keep zero-shot and fine-tuned tracks separate.

```sh
make plan ID=beir
make download ID=beir
make verify ID=beir
```

## 45 · [OGBN-Arxiv](docs/datasets/arxiv/) (`arxiv`)

[Source](https://ogb.stanford.edu/docs/nodeprop/) · [Statistics](docs/datasets/arxiv/stats.json) · Measured

- **Access:** Open Graph Benchmark · Stanford SNAP · Rust · 83.06 MB
- **Structure:** 128 features, 40 topics
- **Split:** 90,941 train / 29,799 valid / 48,603 test
- **Summary:** 1,166,243 directed citations. Train through 2017, validate 2018, test 2019 onward. Keep transductive results separate.
- **Evaluation:** Accuracy ↑ · Use official temporal splits and record graph direction.

```sh
make plan ID=arxiv
make download ID=arxiv
make verify ID=arxiv
```

## 46 · [ESC-50](docs/datasets/esc/) (`esc`)

[Source](https://github.com/karolpiczak/ESC-50) · [Statistics](docs/datasets/esc/stats.json) · Measured

- **Access:** Karol J. Piczak · ESC-50 · Rust · 645.83 MB
- **Structure:** 50 classes, 40 examples each
- **Split:** 5 folds of 400 clips
- **Summary:** The archive contains 2,000 five-second WAV clips. Check non-commercial terms and source licences.
- **Evaluation:** Accuracy ↑ · Use five supplied folds to avoid source recording overlap.

```sh
make plan ID=esc
make download ID=esc MAX_MIB=616
make verify ID=esc
```

## 47 · [Speech Commands](docs/datasets/speech/) (`speech`)

[Source](https://www.tensorflow.org/datasets/catalog/speech_commands) · [Statistics](docs/datasets/speech/stats.json) · File manifest checked

- **Access:** TensorFlow · Speech Commands v0.02 · Rust · 2.54 GB · registry pin
- **Structure:** 12 TFDS labels including silence and unknown
- **Split:** 85,511 train / 10,102 validation / 4,890 test
- **Summary:** The two raw archives need the TFDS transformation to produce the reported 12-label task. Keep its scores separate from those for the 35-word task.
- **Evaluation:** Accuracy ↑ · Use the TensorFlow Datasets split and its label mapping.

```sh
make plan ID=speech
make download ID=speech MAX_MIB=2424
make verify ID=speech
```

## 48 · [MVTec AD](docs/datasets/mvtec/) (`mvtec`)

[Source](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) · [Statistics](docs/datasets/mvtec/stats.json) · File manifest checked

- **Access:** MVTec Software · original AD · Rust · 5.26 GB · registry pin
- **Structure:** 15 categories with defect masks
- **Split:** 3,629 train / 1,725 test
- **Summary:** Use original AD, not AD 2. Start with bottle. Review non-commercial terms before use.
- **Evaluation:** Image AUROC ↑ · Fit on normal training images only. Report pixel AUROC separately.

```sh
make plan ID=mvtec
make download ID=mvtec MAX_MIB=5022
make verify ID=mvtec
```

## 49 · [COCO 2017](docs/datasets/coco/) (`coco`)

[Source](https://cocodataset.org/#download) · [Statistics](docs/datasets/coco/stats.json) · File manifest checked

- **Access:** COCO Consortium · 2017 detection · Rust · 20.41 GB · registry pin
- **Structure:** 80 object categories
- **Split:** 118,287 train / 5,000 validation
- **Summary:** Start with val2017 and matching instances annotations. Use train2017 for training. Respect individual image rights.
- **Evaluation:** COCO AP ↑ · Use COCOeval for bounding boxes and masks separately.

```sh
make plan ID=coco
make download ID=coco MAX_MIB=19461
make verify ID=coco
```

## 50 · [Criteo Click Logs](docs/datasets/click/) (`click`)

[Source](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) · [Statistics](docs/datasets/click/stats.json) · File manifest checked

- **Access:** Criteo AI Lab · Hugging Face · Rust · 97.08 MB
- **Structure:** 13 numerical and 26 categorical features
- **Split:** Proposed days 1–22 train, 23 validation, 24 test
- **Summary:** Hugging Face snapshot has 24 day partitions. Command gets one Parquet shard only. Use a separate full-scale track.
- **Evaluation:** Log loss ↓ · Stream partitions in order. Fit categorical dictionaries on training only.

```sh
make plan ID=click
make download ID=click
make verify ID=click
```
