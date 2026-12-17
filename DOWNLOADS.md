# Download and statistics guide

17 December 2026 · [Catalogue](DATASETS.md) · [Machine-readable details](downloads.json)

Run from the project root after the [Python setup](README.md). The nine public P1 sources take 118,971,360 bytes to transfer, excluding dependencies. CSVs and extracted files require extra space. P2 through P5 commands obtain source data only. Check provider terms before use.

## Kaggle setup

Install the current CLI with `python -m pip install -U kaggle` and use `kaggle auth login` locally. Open each competition link and check access and rules before downloading. All eight unauthenticated file-list checks returned 401. The first command for each competition prints file sizes. The second downloads into its own directory. Private test targets are generally withheld.

## Reading the numbers

Measured means the local data was inspected. Header checks establish transfer size only. Other figures come from the linked sources. MB and GB are decimal. Sizes exclude unpacking and caches. Missing cells and repeated rows describe the prepared P1 frames before imputation, including the target. Exact repetitions need not be the same event.

## 01 · P1 · Breast Cancer Wisconsin (`cancer`)

[Source](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) · [Reference](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) · Measured

- **Implementation** measured baseline · Suggested baseline Logistic regression
- **Further reading** [scikit-learn.org / sklearn.datasets.load_breast_cancer.html](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_breast_cancer.html)
- **Access** Atlas • built in · Bundled
- **Split** 455 train / 114 test
- **Structure** 30 numeric features
- **Statistics** 212 malignant (37.26%), 357 benign. Atlas treats malignant as 1.
- **Evaluation** ROC-AUC ↑ · Stratified split. Malignant is positive. Check probability estimates.
- **Prepared data** 0 missing cells and 0 repeated rows

```bash
python atlas.py cancer --export
```

## 02 · P1 · California Housing (`housing`)

[Source](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) · [Reference](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) · Measured

- **Implementation** measured baseline · Suggested baseline Extra Trees
- **Further reading** [github.com / handson-ml2](https://github.com/ageron/handson-ml2)
- **Access** Atlas • on demand · 1.424 MB
- **Split** 16,512 train / 4,128 test
- **Structure** 9 features including ocean proximity
- **Statistics** Target mean US$206,855.82. Range US$14,999 to US$500,001. Missing bedrooms in 207 rows.
- **Evaluation** RMSE ↓ · Random split. Géron edition with ocean proximity and missing bedrooms. Predict US dollars.
- **Prepared data** 207 missing cells and 0 repeated rows

```bash
python atlas.py housing --export
```

## 03 · P1 · Concrete Strength (`concrete`)

[Source](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) · [Reference](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) · Measured

- **Implementation** measured baseline · Suggested baseline Ridge, Extra Trees
- **Further reading** [doi.org / S0008-8846(98)00165-3](https://doi.org/10.1016/S0008-8846(98)00165-3)
- **Access** Atlas • on demand · 0.034 MB
- **Split** 824 train / 206 test
- **Structure** 8 numeric features
- **Statistics** Mean 35.82 MPa. Range 2.33 to 82.60. Six test rows also occur in training. Report a separate grouped split by mix for robustness.
- **Evaluation** RMSE ↓ · Random split. Predict compressive strength in MPa from mix and age.
- **Prepared data** 0 missing cells and 25 repeated rows

```bash
python atlas.py concrete --export
```

## 04 · P1 · Bank Marketing (`bank`)

[Source](https://archive.ics.uci.edu/dataset/222/bank+marketing) · [Reference](https://archive.ics.uci.edu/dataset/222/bank+marketing) · Measured

- **Implementation** measured baseline · Suggested baseline Logistic regression, CatBoost
- **Further reading** [doi.org / j.dss.2014.03.001](https://doi.org/10.1016/j.dss.2014.03.001)
- **Access** Atlas • on demand · 1.024 MB
- **Split** 36,168 train / 9,043 test
- **Structure** 15 features after removing duration
- **Statistics** 5,289 subscriptions (11.70%). Five exact test matches in training. The string unknown is a category.
- **Evaluation** AP ↑ · Stratified split. Exclude call duration because it is unknown before a call.
- **Prepared data** 0 missing cells and 16 repeated rows

```bash
python atlas.py bank --export
```

## 05 · P1 · Forest CoverType (`cover`)

[Source](https://archive.ics.uci.edu/dataset/31/covertype) · [Reference](https://archive.ics.uci.edu/dataset/31/covertype) · Measured

- **Implementation** measured baseline · Suggested baseline Random forest, LightGBM
- **Further reading** [scikit-learn.org / sklearn.datasets.fetch_covtype.html](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_covtype.html)
- **Access** Atlas • on demand · 11.251 MB
- **Split** 464,809 train / 116,203 test
- **Structure** 54 predictors, 7 classes
- **Statistics** Smallest class 2,747, largest 283,301. Inspect macro-F1 as well as accuracy.
- **Evaluation** Accuracy ↑ · Stratified split across seven cover types. Measure tree throughput.
- **Prepared data** 0 missing cells and 0 repeated rows

```bash
python atlas.py cover --export
```

## 06 · P1 · Credit Card Fraud (`fraud`)

[Source](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) · [Reference](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) · Measured

- **Implementation** measured baseline · Suggested baseline Class-weighted logistic regression
- **Further reading** [doi.org / SSCI.2015.33](https://doi.org/10.1109/SSCI.2015.33)
- **Access** Atlas • on demand · 69.156 MB
- **Split** 227,845 train / 56,962 test
- **Structure** 30 predictors including Time and Amount
- **Statistics** 492 frauds (0.173%). No exact test matches in training. Compare AP with the held-out prevalence.
- **Evaluation** AP ↑ · Chronological holdout with timestamp ties kept together. Estimate rare-event precision.
- **Prepared data** 0 missing cells and 1,081 repeated rows

```bash
python atlas.py fraud --export
```

## 07 · P1 · Fashion-MNIST (`fashion`)

[Source](https://github.com/zalandoresearch/fashion-mnist) · [Reference](https://github.com/zalandoresearch/fashion-mnist) · Measured

- **Implementation** measured baseline · Suggested baseline Extra Trees, small CNN
- **Further reading** [arxiv.org / 1708.07747](https://arxiv.org/abs/1708.07747) · [github.com / fashion-mnist](https://github.com/zalandoresearch/fashion-mnist)
- **Access** Atlas • on demand · 30.879 MB
- **Split** 60,000 train / 10,000 test
- **Structure** 28 × 28 greyscale, 10 classes
- **Statistics** 7,000 images per class overall. Keep the official train and test archives separate.
- **Evaluation** Accuracy ↑ · Official 60k / 10k split. Use 784 raw pixels per image.
- **Prepared data** 0 missing cells and 0 repeated rows

```bash
python atlas.py fashion --export
```

## 08 · P1 · MovieLens 100K (`movies`)

[Source](https://grouplens.org/datasets/movielens/100k/) · [Reference](https://grouplens.org/datasets/movielens/100k/) · Measured

- **Implementation** measured baseline · Suggested baseline Item mean, biased SVD
- **Further reading** [doi.org / 2827872](https://doi.org/10.1145/2827872) · [surpriselib.com / surpriselib.com](https://surpriselib.com/)
- **Access** Atlas • on demand · 4.924 MB
- **Split** 80,000 train / 20,000 test
- **Structure** 943 users, 1,682 films
- **Statistics** 100,000 ratings from 1 to 5. About 6.30% of the user–film matrix is observed.
- **Evaluation** RMSE ↓ · Official u1 split. Predict explicit ratings using training item means.
- **Prepared data** 0 missing cells and 0 repeated rows

```bash
python atlas.py movies --export
```

## 09 · P1 · Bike Sharing (`bike`)

[Source](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) · [Reference](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) · Measured

- **Implementation** measured baseline · Suggested baseline Seasonal naive, histogram boosting
- **Further reading** [scikit-learn.org / plot_time_series_lagged_features.html](https://scikit-learn.org/stable/auto_examples/applications/plot_time_series_lagged_features.html)
- **Access** Atlas • on demand · 0.280 MB
- **Split** 13,903 train / 3,476 test
- **Structure** 7 calendar features
- **Statistics** Mean 189.46 hires per hour. Range 1 to 977. Fifteen test rows match training after calendar projection.
- **Evaluation** MAE ↓ · Time order. Calendar features only. Exclude realised weather and component counts.
- **Prepared data** 0 missing cells and 541 repeated rows

```bash
python atlas.py bike --export
```

## 10 · P1 · House Prices (`ames`)

[Source](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data) · [Reference](https://github.com/Rswcf/houseprices_kaggle) · Reported • sign-in required

- **Implementation** fixture only · Suggested baseline Elastic net, CatBoost
- **Further reading** [jse.amstat.org / decock.pdf](https://jse.amstat.org/v19n3/decock.pdf)
- **Access** Kaggle competition · Check live file list
- **Split** 1,460 labelled / 1,459 blind
- **Structure** 79 predictors plus Id and SalePrice
- **Statistics** Atlas uses 1,168 / 292 from train.csv. The blind test is separate.
- **Evaluation** Log RMSE ↓ · Local holdout on labelled train.csv only. Drop Id. Requires competition access.

```bash
kaggle competitions files house-prices-advanced-regression-techniques --page-size 100
kaggle competitions download house-prices-advanced-regression-techniques -p data/ames --unzip
python atlas.py ames --export
```

## 11 · P2 · Home Credit Default Risk (`credit`)

[Source](https://www.kaggle.com/competitions/home-credit-default-risk) · [Reference](https://jkunst.com/risk3r/reference/home_credit_application.html) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Aggregations + LightGBM
- **Further reading** [www.kaggle.com / 64821](https://www.kaggle.com/competitions/home-credit-default-risk/discussion/64821)
- **Access** Kaggle competition · Check live file list
- **Split** 307,511 labelled / 48,744 blind
- **Structure** 122 columns in application_train.csv
- **Statistics** 24,825 positives (8.07%). Count applicants separately from their bureau and loan histories.
- **Evaluation** ROC-AUC ↑ · Split by applicant before joining credit histories.

```bash
kaggle competitions files home-credit-default-risk --page-size 100
kaggle competitions download home-credit-default-risk -p data/credit --unzip
```

## 12 · P2 · Rossmann Store Sales (`rossmann`)

[Source](https://www.kaggle.com/competitions/rossmann-store-sales) · [Reference](https://github.com/paulhendricks/kaggle-rossmann-store-sales/blob/master/data/original/README.md) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Seasonal naive, entity embeddings
- **Further reading** [arxiv.org / 1604.06737](https://arxiv.org/abs/1604.06737) · [www.kaggle.com / neokami-inc-code-sharing-3rd-place-category-embedd](https://www.kaggle.com/competitions/rossmann-store-sales/writeups/neokami-inc-code-sharing-3rd-place-category-embedd)
- **Access** Kaggle competition · Check live file list
- **Split** 1,017,209 train / 41,088 blind
- **Structure** 1,115 stores, daily sales
- **Statistics** Join store.csv by Store. Customers is absent at forecast time. Hold back the last six weeks.
- **Evaluation** RMSPE ↓ · Backtest the final six weeks. Exclude zero sales when scoring.

```bash
kaggle competitions files rossmann-store-sales --page-size 100
kaggle competitions download rossmann-store-sales -p data/rossmann --unzip
```

## 13 · P2 · MSLR-WEB10K (`mslr`)

[Source](https://www.microsoft.com/en-us/research/project/mslr/) · [Reference](https://www.microsoft.com/en-us/research/project/mslr/) · Published

- **Implementation** acquisition recipe · Suggested baseline LambdaMART
- **Further reading** [github.com / lambdarank](https://github.com/microsoft/LightGBM/tree/master/examples/lambdarank)
- **Access** Microsoft • manual · ≈1.2 GB
- **Split** Five folds with train / validation / test
- **Structure** 136 features per query–URL pair
- **Statistics** 1,200,192 pairs, 10,000 queries, grades 0 to 4. Do not concatenate folds.
- **Evaluation** NDCG@10 ↑ · Use provided folds and keep each query intact.

```text
Open the Microsoft source and select MSLR-WEB10K. Save the ZIP to data/mslr/. Verify MD5 97c5d4e7c171e475c91d7031e4fd8e79.
```

## 14 · P2 · IEEE-CIS Fraud (`ieee`)

[Source](https://www.kaggle.com/competitions/ieee-fraud-detection) · [Reference](https://github.com/peyamikenanoglu/ieee-fraud-detection/blob/main/notebooks/dataset_notes.md) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Time-aware LightGBM
- **Further reading** [www.kaggle.com / discussion](https://www.kaggle.com/competitions/ieee-fraud-detection/discussion)
- **Access** Kaggle competition · Check live file list
- **Split** 590,540 train / 506,691 blind
- **Structure** 394 train transaction columns
- **Statistics** 144,233 train identity rows. Left join on TransactionID to retain missing identities.
- **Evaluation** ROC-AUC ↑ · Join identity data by transaction and reserve future events.

```bash
kaggle competitions files ieee-fraud-detection --page-size 100
kaggle competitions download ieee-fraud-detection -p data/ieee --unzip
```

## 15 · P2 · 20 Newsgroups (`news`)

[Source](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html) · [Reference](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_20newsgroups.html) · Reported • host blocked

- **Implementation** acquisition recipe · Suggested baseline TF-IDF + linear SVM
- **Further reading** [scikit-learn.org / sklearn.datasets.fetch_20newsgroups.html](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_20newsgroups.html)
- **Access** scikit-learn download · Unverified
- **Split** 11,314 train / 7,532 test
- **Structure** 18,846 documents, 20 topics
- **Statistics** Vocabulary size depends on tokenisation. Fit TF-IDF on training only. The download returned HTTP 403 here.
- **Evaluation** Macro-F1 ↑ · Use official split and strip headers, footers and quotes.

```bash
python -c "from sklearn.datasets import fetch_20newsgroups as f; print([len(f(subset=s, data_home='data/news', remove=('headers','footers','quotes')).data) for s in ('train','test')])"
```

## 16 · P2 · Santander Transactions (`santander`)

[Source](https://www.kaggle.com/competitions/santander-customer-transaction-prediction) · [Reference](https://www.kaggle.com/competitions/santander-customer-transaction-prediction) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Logistic regression, LightGBM
- **Further reading** [www.kaggle.com / leaderboard](https://www.kaggle.com/competitions/santander-customer-transaction-prediction/leaderboard)
- **Access** Kaggle competition · Check live file list
- **Split** 200,000 labelled / 200,000 blind
- **Structure** 200 numerical predictors
- **Statistics** 202 training columns including ID_code and target. Exclude ID_code from features.
- **Evaluation** ROC-AUC ↑ · Stratify folds and fit distribution features within each fold.

```bash
kaggle competitions files santander-customer-transaction-prediction --page-size 100
kaggle competitions download santander-customer-transaction-prediction -p data/santander --unzip
```

## 17 · P2 · Porto Seguro (`porto`)

[Source](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction) · [Reference](https://github.com/MSK-237/porto-seguro-safe-driver-prediction) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline LightGBM
- **Further reading** [www.kaggle.com / leaderboard](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction/leaderboard)
- **Access** Kaggle competition · Check live file list
- **Split** 595,212 labelled / 892,816 blind
- **Structure** 57 features plus id and target
- **Statistics** Binary claim outcome. Review the -1 missing-value code before encoding.
- **Evaluation** Gini ↑ · Track normalised Gini and handle missing-value codes.

```bash
kaggle competitions files porto-seguro-safe-driver-prediction --page-size 100
kaggle competitions download porto-seguro-safe-driver-prediction -p data/porto --unzip
```

## 18 · P2 · Human Activity Recognition (`har`)

[Source](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) · [Reference](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) · Measured

- **Implementation** acquisition recipe · Suggested baseline Standardised SVM
- **Further reading** [doi.org / C54S4K](https://doi.org/10.24432/C54S4K)
- **Access** Direct download · 61.006 MB
- **Split** 7,352 train / 2,947 test
- **Structure** 561 features per window
- **Statistics** 30 participants, six activities. Extract the inner UCI HAR Dataset.zip as well.
- **Evaluation** Macro-F1 ↑ · Keep the official participant split.
- **SHA-256** `c00b803081a5c797cd5e4b83700a9810b38d53d9d84e01917e090e1fdbc81031`

```bash
mkdir -p data/har
curl -fL --retry 3 -o data/har/har.zip 'https://archive.ics.uci.edu/static/public/240/human+activity+recognition+using+smartphones.zip'
```

## 19 · P2 · IMDb Reviews (`imdb`)

[Source](https://ai.stanford.edu/~amaas/data/sentiment/) · [Reference](https://ai.stanford.edu/~amaas/data/sentiment/) · Header checked

- **Implementation** acquisition recipe · Suggested baseline TF-IDF + logistic regression
- **Further reading** [aclanthology.org / P11-1015](https://aclanthology.org/P11-1015/) · [huggingface.co / imdb](https://huggingface.co/datasets/stanfordnlp/imdb)
- **Access** Direct download · 84.13 MB
- **Split** 25,000 train / 25,000 test
- **Structure** 50,000 labelled reviews, binary
- **Statistics** A further 50,000 unlabelled reviews are separate. The full transfer timed out here.
- **Evaluation** Accuracy ↑ · Use the supplied split. Fit vocabulary on training reviews.

```bash
mkdir -p data/imdb
curl -fL --retry 3 -o data/imdb/aclImdb_v1.tar.gz 'https://ai.stanford.edu/~amaas/data/sentiment/aclImdb_v1.tar.gz'
```

## 20 · P2 · CIFAR-10 (`cifar`)

[Source](https://www.cs.toronto.edu/~kriz/cifar.html) · [Reference](https://www.cs.toronto.edu/~kriz/cifar.html) · Header checked

- **Implementation** acquisition recipe · Suggested baseline Small CNN, linear probe
- **Further reading** [www.cs.toronto.edu / learning-features-2009-TR.pdf](https://www.cs.toronto.edu/~kriz/learning-features-2009-TR.pdf) · [huggingface.co / cifar10](https://huggingface.co/datasets/uoft-cs/cifar10)
- **Access** Direct download · 170.50 MB
- **Split** 50,000 train / 10,000 test
- **Structure** 32 × 32 RGB, 10 classes
- **Statistics** 6,000 examples per class overall. Python archive MD5 c58f30108f718f92721af3b95e74349a.
- **Evaluation** Accuracy ↑ · Separate raw pixels and pretrained embeddings in reports.

```bash
mkdir -p data/cifar
curl -fL --retry 3 -o data/cifar/cifar-10-python.tar.gz 'https://www.cs.toronto.edu/~kriz/cifar-10-python.tar.gz'
```

## 21 · P3 · HIGGS (`higgs`)

[Source](https://archive.ics.uci.edu/dataset/280/higgs) · [Reference](https://archive.ics.uci.edu/dataset/280/higgs) · Published

- **Implementation** acquisition recipe · Suggested baseline Histogram boosting
- **Further reading** [arxiv.org / 1402.4735](https://arxiv.org/abs/1402.4735)
- **Access** Direct download · ≈2.6 GB
- **Split** 10,500,000 train / 500,000 test
- **Structure** 28 predictors plus label
- **Statistics** 21 low-level and 7 derived features. The ZIP contains a gzip CSV. Stream batches in source order.
- **Evaluation** ROC-AUC ↑ · Reserve the last 500k observations as in the source study.

```bash
mkdir -p data/higgs
curl -fL --retry 3 -o data/higgs/higgs.zip 'https://archive.ics.uci.edu/static/public/280/higgs.zip'
```

## 22 · P3 · M5 Forecasting (`m5`)

[Source](https://github.com/Mcompetitions/M5-methods) · [Reference](https://github.com/Mcompetitions/M5-methods) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Seasonal naive, pooled LightGBM
- **Further reading** [www.kaggle.com / m5-forecasting-accuracy](https://www.kaggle.com/competitions/m5-forecasting-accuracy) · [github.com / M5-methods](https://github.com/Mcompetitions/M5-methods)
- **Access** Kaggle competition · Check live file list
- **Split** 1,913 days + 28 validation + 28 evaluation
- **Structure** 3,049 products × 10 stores
- **Statistics** 30,490 bottom series, 42,840 including aggregates. The evaluation training file contains 1,941 days. See source for the organisers’ Dataset folder and scoring code.
- **Evaluation** WRMSSE ↓ · Use the official hierarchy, weights and 28-day horizon.

```bash
kaggle competitions files m5-forecasting-accuracy --page-size 100
kaggle competitions download m5-forecasting-accuracy -p data/m5 --unzip
```

## 23 · P3 · OTTO (`otto`)

[Source](https://github.com/otto-de/recsys-dataset) · [Reference](https://github.com/otto-de/recsys-dataset/blob/main/KAGGLE.md) · Reported • sign-in required

- **Implementation** acquisition recipe · Suggested baseline Co-visitation + ranker
- **Further reading** [www.kaggle.com / otto-recommender-system](https://www.kaggle.com/competitions/otto-recommender-system) · [github.com / recsys-dataset](https://github.com/otto-de/recsys-dataset) · [www.kaggle.com / nikhilmishra-6th-place-solution](https://www.kaggle.com/competitions/otto-recommender-system/writeups/nikhilmishra-6th-place-solution)
- **Access** Kaggle competition · Check live file list
- **Split** 12,899,779 train / 1,671,803 test sessions
- **Structure** 1,855,603 training items
- **Statistics** 216,716,096 training events. The research release has complete sessions. Kaggle hides test suffixes.
- **Evaluation** Weighted Recall@20 ↑ · Hold out session suffixes and score clicks, carts and orders.

```bash
kaggle competitions files otto-recommender-system --page-size 100
kaggle competitions download otto-recommender-system -p data/otto --unzip
# Alternative research release, separate directory
kaggle datasets download -d otto/recsys-dataset -p data/otto-research --unzip
```

## 24 · P3 · Digits (`digits`)

[Source](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html) · [Reference](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_digits.html) · Measured

- **Implementation** acquisition recipe · Suggested baseline K-means++
- **Further reading** [scikit-learn.org / sklearn.datasets.load_digits.html](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_digits.html)
- **Access** scikit-learn built in · Bundled
- **Split** Full set for clustering
- **Structure** 1,797 images × 64 features
- **Statistics** 8 × 8 greyscale, ten classes. Use labels only for scoring.
- **Evaluation** ARI ↑ · Use labels only for scoring. Repeat clustering across seeds.

```bash
python -c "from sklearn.datasets import load_digits; print(load_digits().data.shape)"
```

## 25 · P3 · AnnThyroid (`thyroid`)

[Source](https://github.com/Minqi824/ADBench) · [Reference](https://github.com/Minqi824/ADBench) · Measured

- **Implementation** acquisition recipe · Suggested baseline Isolation Forest
- **Further reading** [arxiv.org / 2206.09426](https://arxiv.org/abs/2206.09426) · [github.com / ADBench](https://github.com/Minqi824/ADBench)
- **Access** Direct download · 66.55 kB
- **Split** No fixed split in NPZ
- **Structure** 7,200 examples × 6 features
- **Statistics** 534 anomalies (7.42%). Keep y out of the input features. Record the split and contamination protocol.
- **Evaluation** AP ↑ · Keep labels hidden during unsupervised fitting.
- **SHA-256** `e738f7c58a8740d2c4aac4c71ff49ce5e1d1aa16f44178135fc9c09df05fad1b`

```bash
mkdir -p data/thyroid
curl -fL --retry 3 -o data/thyroid/2_annthyroid.npz 'https://raw.githubusercontent.com/Minqi824/ADBench/main/adbench/datasets/Classical/2_annthyroid.npz'
```

## 26 · P3 · ECG5000 (`ecg`)

[Source](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) · [Reference](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) · Measured

- **Implementation** acquisition recipe · Suggested baseline 1-NN with DTW
- **Further reading** [arxiv.org / 1810.07758](https://arxiv.org/abs/1810.07758)
- **Access** Direct download · 10.614 MB
- **Split** 500 train / 4,500 test
- **Structure** 140 time steps per beat
- **Statistics** Five classes. Each TXT row starts with the label. The archive has multiple formats of the same beats.
- **Evaluation** Macro-F1 ↑ · Preserve supplied split and report per-class recall.
- **SHA-256** `41f6de20ac895e9ce31753860995518951f1ed42a405d0e51c909d27e3b3c5a4`

```bash
mkdir -p data/ecg
curl -fL --retry 3 -o data/ecg/ECG5000.zip 'https://www.timeseriesclassification.com/aeon-toolkit/ECG5000.zip'
```

## 27 · P3 · OGBG-MolHIV (`mol`)

[Source](https://ogb.stanford.edu/docs/graphprop/) · [Reference](https://ogb.stanford.edu/docs/graphprop/) · Measured

- **Implementation** acquisition recipe · Suggested baseline Fingerprint forest, GIN
- **Further reading** [arxiv.org / 2005.00687](https://arxiv.org/abs/2005.00687) · [ogb.stanford.edu / leader_graphprop](https://ogb.stanford.edu/docs/leader_graphprop/)
- **Access** Direct download · 2.063 MB
- **Split** 32,901 train / 4,113 valid / 4,113 test
- **Structure** 41,127 molecular graphs
- **Statistics** 1,443 positives (3.51%). Keep the three scaffold index files intact.
- **Evaluation** ROC-AUC ↑ · Use the scaffold split. Compare fingerprint and graph models separately.
- **SHA-256** `47d747664b9e1653de5aac99bf26c015d88a3daa474f5a32f3fe5c014111375b`

```bash
mkdir -p data/mol
curl -fL --retry 3 -o data/mol/hiv.zip 'https://snap.stanford.edu/ogb/data/graphproppred/csv_mol_download/hiv.zip'
```

## 28 · P3 · RelBench Amazon (`rel`)

[Source](https://github.com/stanford-star/relbench) · [Reference](https://huggingface.co/datasets/stanford-star/relbench-v1/tree/main/rel-amazon) · File manifest checked

- **Implementation** acquisition recipe · Suggested baseline Point-in-time features + GBDT
- **Further reading** [arxiv.org / 2407.20060](https://arxiv.org/abs/2407.20060) · [huggingface.co / rel-amazon](https://huggingface.co/datasets/stanford-star/relbench-v1/tree/main/rel-amazon)
- **Access** RelBench v3 · 7.44 GB database + 24.68 MB churn
- **Split** Task-specific temporal tables
- **Structure** 3 tables, about 15M rows in total
- **Statistics** Seven tasks. Churn means no reviews in the next 91 days for a previously active customer. The three Parquet tables total 7,435,026,130 bytes. Churn splits add 24,681,339 bytes.
- **Evaluation** ROC-AUC ↑ · Begin with user churn and enforce point-in-time joins.

```bash
python -m pip install 'relbench>=3,<4'
python -c "import relbench; d=relbench.load_dataset('rel-amazon'); t=d.load_task('user-churn'); print({s:len(t.get_table(s).df) for s in ('train','val','test')})"
```

## 29 · P3 · Amazon Reviews 2023 (`amazon`)

[Source](https://amazon-reviews-2023.github.io/) · [Reference](https://amazon-reviews-2023.github.io/) · Header checked

- **Implementation** acquisition recipe · Suggested baseline Popularity, item similarity
- **Further reading** [arxiv.org / 2403.03952](https://arxiv.org/abs/2403.03952) · [huggingface.co / Amazon-Reviews-2023](https://huggingface.co/datasets/McAuley-Lab/Amazon-Reviews-2023)
- **Access** Direct download · 94.44 MB subset
- **Split** Choose temporal splits by category
- **Structure** 571.54M reviews across 33 categories
- **Statistics** Full release spans May 1996 to September 2023. Command downloads only All_Beauty with about 701,500 reviews.
- **Evaluation** NDCG@10 ↑ · Start with one category and freeze time cut-offs and candidate sets.

```bash
mkdir -p data/amazon
curl -fL --retry 3 -o data/amazon/All_Beauty.jsonl.gz 'https://mcauleylab.ucsd.edu/public_datasets/data/amazon_2023/raw/review_categories/All_Beauty.jsonl.gz'
```

## 30 · P3 · Camelyon17 (`cam`)

[Source](https://wilds.stanford.edu/leaderboard/) · [Reference](https://github.com/p-lambda/wilds/blob/main/wilds/datasets/camelyon17_dataset.py) · Published

- **Implementation** acquisition recipe · Suggested baseline DenseNet121
- **Further reading** [arxiv.org / 2012.07421](https://arxiv.org/abs/2012.07421) · [github.com / wilds](https://github.com/p-lambda/wilds) · [huggingface.co / wilds-camelyon17](https://huggingface.co/datasets/pangwei/wilds-camelyon17)
- **Access** WILDS v1.0 data · ≈10.66 GB
- **Split** 302,436 train / 33,560 ID validation / 34,904 OOD validation / 85,054 test
- **Structure** 455,954 patches of 96 × 96 pixels
- **Statistics** Five hospitals. Report out-of-distribution test accuracy separately from in-distribution validation.
- **Evaluation** OOD accuracy ↑ · Evaluate on held-out hospitals. Declare pretraining.

```bash
python -m pip install wilds
python -c "from wilds import get_dataset; d=get_dataset(dataset='camelyon17',root_dir='data',download=True); print(len(d))"
```

## 31 · P4 · RCV1-v2 (`rcv1`)

[Source](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) · [Reference](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) · Published

- **Implementation** acquisition recipe · Suggested baseline One-vs-rest SGD
- **Further reading** [www.jmlr.org / lewis04a.pdf](https://www.jmlr.org/papers/volume5/lewis04a/lewis04a.pdf)
- **Access** scikit-learn · Cache dependent
- **Split** 23,149 train / 781,265 test
- **Structure** 47,236 sparse predictors, 103 topics
- **Statistics** One document may have multiple labels. Add macro-F1 for rare topics.
- **Evaluation** Micro-F1 ↑ · Tune thresholds on training folds. Never densify.

```bash
python -c "from sklearn.datasets import fetch_rcv1 as f; print(f(data_home='data/rcv1').data.shape)"
```

## 32 · P4 · Energy Efficiency (`energy`)

[Source](https://archive.ics.uci.edu/dataset/242/energy+efficiency) · [Reference](https://archive.ics.uci.edu/dataset/242/energy+efficiency) · Measured

- **Implementation** acquisition recipe · Suggested baseline Multi-output ridge, forest
- **Further reading** [doi.org / j.enbuild.2012.03.003](https://doi.org/10.1016/j.enbuild.2012.03.003)
- **Access** Direct download · 0.076 MB
- **Split** Proposed 5 grouped folds
- **Structure** 8 features and 2 responses
- **Statistics** Heating and cooling loads. Remove empty spreadsheet padding only.
- **Evaluation** Per-target RMSE ↓ · Group by building geometry. Preserve both outputs.
- **SHA-256** `499441eee27929a4b00417f58fd8c63c9cc14b8a71520cd0dd27fcb626738351`

```bash
mkdir -p data/energy
curl -fL --retry 3 -o data/energy/energy+efficiency.zip 'https://archive.ics.uci.edu/static/public/242/energy+efficiency.zip'
```

## 33 · P4 · SIFT1M (`sift`)

[Source](https://ann-benchmarks.com/) · [Reference](https://ann-benchmarks.com/) · Header checked

- **Implementation** acquisition recipe · Suggested baseline Exact kNN vs HNSW
- **Further reading** [arxiv.org / 1807.05614](https://arxiv.org/abs/1807.05614) · [github.com / ann-benchmarks](https://github.com/erikbern/ann-benchmarks)
- **Access** Direct download · 525.13 MB
- **Split** 1M base / 10,000 queries
- **Structure** 128 dimensions
- **Statistics** Use the HDF5 train, test, neighbors and distances arrays. Tune search depth separately.
- **Evaluation** Recall@10 ↑ · Use Euclidean distance and provided exact neighbours. Record QPS and index bytes.

```bash
mkdir -p data/sift
curl -fL --retry 3 -o data/sift/sift-128-euclidean.hdf5 'https://ann-benchmarks.com/sift-128-euclidean.hdf5'
```

## 34 · P4 · Electricity (`electricity`)

[Source](https://www.openml.org/d/151) · [Reference](https://www.openml.org/d/151) · File manifest checked

- **Implementation** acquisition recipe · Suggested baseline Persistence, incremental SGD
- **Further reading** [github.com / river](https://github.com/online-ml/river)
- **Access** scikit-learn · Cache dependent
- **Split** Proposed 1,000 warm-up / 44,312 streamed
- **Structure** 8 inputs and binary price movement
- **Statistics** NSW electricity market. Compare with persistence. Record drift recovery in a 1,000-row rolling window.
- **Evaluation** Rolling accuracy ↑ · Preserve row order. Predict before updating each time.

```bash
python -c "from sklearn.datasets import fetch_openml; print(fetch_openml(data_id=151,data_home='data/electricity').data.shape)"
```

## 35 · P4 · Adult Census Income (`adult`)

[Source](https://archive.ics.uci.edu/dataset/2/adult) · [Reference](https://archive.ics.uci.edu/dataset/2/adult) · Measured

- **Implementation** acquisition recipe · Suggested baseline Logistic regression, CatBoost
- **Further reading** [github.com / fairlearn](https://github.com/fairlearn/fairlearn)
- **Access** Direct download · 0.620 MB
- **Split** 32,561 train / 16,281 test
- **Structure** 14 inputs, two income bands
- **Statistics** Ignore test preamble, remove trailing label periods and trim whitespace. Treat ? as missing.
- **Evaluation** ROC-AUC ↑ · Report calibration and subgroup error rates with counts. Avoid individual decisions.
- **SHA-256** `7537312dd56c2b98035880805ce99e68183a30ee468aa5329d6df0fbb3cc21bb`

```bash
mkdir -p data/adult
curl -fL --retry 3 -o data/adult/adult.zip 'https://archive.ics.uci.edu/static/public/2/adult.zip'
```

## 36 · P4 · GloVe-100 (`glove`)

[Source](https://ann-benchmarks.com/) · [Reference](https://ann-benchmarks.com/) · Header checked

- **Implementation** acquisition recipe · Suggested baseline Exact cosine vs HNSW
- **Further reading** [aclanthology.org / D14-1162](https://aclanthology.org/D14-1162/) · [github.com / ann-benchmarks](https://github.com/erikbern/ann-benchmarks)
- **Access** Direct download · 485.41 MB
- **Split** 1,183,514 base / 10,000 queries
- **Structure** 100 dimensions
- **Statistics** The ANN edition reserves queries from the vocabulary. Handle zero norms explicitly.
- **Evaluation** Recall@10 ↑ · Use angular distance and supplied ground truth. Record QPS and build time.

```bash
mkdir -p data/glove
curl -fL --retry 3 -o data/glove/glove-100-angular.hdf5 'https://ann-benchmarks.com/glove-100-angular.hdf5'
```

## 37 · P4 · Shuttle (`shuttle`)

[Source](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets) · [Reference](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets) · Measured

- **Implementation** acquisition recipe · Suggested baseline Isolation Forest
- **Further reading** [arxiv.org / 2206.09426](https://arxiv.org/abs/2206.09426) · [github.com / ADBench](https://github.com/Minqi824/ADBench)
- **Access** Direct download · 0.333 MB
- **Split** No predefined split in NPZ
- **Structure** 9 numerical features
- **Statistics** 3,511 anomalies (7.15%). Use ADBench binary variant.
- **Evaluation** AP ↑ · Hide labels while fitting. Repeat across seeds.
- **SHA-256** `26900b0f6be45d9ddb7a402c9b2f956ceda42d23a8ca4cf4406b8bc1352823d1`

```bash
mkdir -p data/shuttle
curl -fL --retry 3 -o data/shuttle/32_shuttle.npz 'https://raw.githubusercontent.com/Minqi824/ADBench/main/adbench/datasets/Classical/32_shuttle.npz'
```

## 38 · P4 · Veterans Lung Cancer (`veterans`)

[Source](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) · [Reference](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) · Published

- **Implementation** acquisition recipe · Suggested baseline Cox proportional hazards
- **Further reading** [github.com / scikit-survival](https://github.com/sebp/scikit-survival)
- **Access** Optional Python package · Bundled with scikit-survival
- **Split** Proposed 5 folds stratified by event
- **Structure** 6 features, event flag and time
- **Statistics** 128 observed events, 9 censored. Small-sample software test only.
- **Evaluation** C-index ↑ · Preserve censoring. Fit encoders inside folds.

```bash
python -m pip install scikit-survival && python -c "from sksurv.datasets import load_veterans_lung_cancer as f; print(f()[0].shape)"
```

## 39 · P4 · MNIST (`mnist`)

[Source](https://www.openml.org/d/554) · [Reference](https://www.openml.org/d/554) · Published

- **Implementation** acquisition recipe · Suggested baseline PCA + K-means
- **Further reading** [huggingface.co / mnist](https://huggingface.co/datasets/ylecun/mnist)
- **Access** scikit-learn · Cache dependent
- **Split** First 60,000 train / last 10,000 test
- **Structure** 784 pixels, ten digits
- **Statistics** Compare cluster assignments with and without PCA. Record reconstruction error and runtime.
- **Evaluation** ARI ↑ · Fit PCA and clustering on training only. Use labels solely for scoring.

```bash
python -c "from sklearn.datasets import fetch_openml; print(fetch_openml(data_id=554,data_home='data/mnist',as_frame=False).data.shape)"
```

## 40 · P4 · Criteo Uplift v2.1 (`uplift`)

[Source](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) · [Reference](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) · File manifest checked

- **Implementation** acquisition recipe · Suggested baseline Two-model logistic regression
- **Further reading** [huggingface.co / criteo-uplift](https://huggingface.co/datasets/criteo/criteo-uplift)
- **Access** Direct download · ~297 MB CSV.gz
- **Split** Proposed 80/10/10
- **Structure** 12 covariates, treatment, exposure, visit, conversion
- **Statistics** Use corrected version. Reject 25,309,483-row release. Treatment ~85%, conversion ~0.292%. Record uplift normalisation.
- **Evaluation** AUUC ↑ · Exclude exposure from inputs. Stratify by assignment and outcome.

```bash
mkdir -p data/uplift
curl -fL --retry 3 -o data/uplift/criteo-research-uplift-v2.1.csv.gz 'https://huggingface.co/datasets/criteo/criteo-uplift/resolve/2424920019e49d52d72c13ac1143ec5d53af276b/criteo-research-uplift-v2.1.csv.gz'
```

## 41 · P5 · NYC Yellow Taxi (`taxi`)

[Source](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) · [Reference](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) · Measured

- **Implementation** acquisition recipe · Suggested baseline Median by pickup zone, GBDT
- **Further reading** [github.com / duckdb](https://github.com/duckdb/duckdb)
- **Access** Direct download · 49.962 MB
- **Split** January 2024, proposed last 7 days held out
- **Structure** 19 raw columns
- **Statistics** 260 distinct pickup IDs before cleaning. Filter out-of-month and invalid trips. Report exclusions. Use a time embargo for trips crossing cut-off.
- **Evaluation** MAE ↓ · Predict duration at pickup. Remove drop-off time and all post-trip values from features.
- **SHA-256** `c4d59da7bbc8abaeeeb1727947ee93d9891a71acb42854bd80db1571b2030510`

```bash
mkdir -p data/taxi
curl -fL --retry 3 -o data/taxi/yellow_tripdata_2024-01.parquet 'https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-01.parquet'
```

## 42 · P5 · Olist (`olist`)

[Source](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) · [Reference](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) · Measured

- **Implementation** acquisition recipe · Suggested baseline Temporal logistic regression
- **Further reading** [www.kaggle.com / data](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce/data)
- **Access** Kaggle dataset · 44.718 MB
- **Split** Proposed time-based 80/10/10
- **Structure** 9 CSV tables, 112,650 order items
- **Statistics** Aggregate items and payments before joining orders. Check customer_unique_id. Handle undelivered orders separately.
- **Evaluation** AP ↑ · Predict late delivery at purchase. Use known-at-order features and completed historical labels only.
- **SHA-256** `967e41e04fc306fe604e2a693f488995a8b41e5047418f8a5c8e4abd6deca784`

```bash
kaggle datasets download -d olistbr/brazilian-ecommerce -p data/olist --unzip
```

## 43 · P5 · RetailRocket (`rocket`)

[Source](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) · [Reference](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) · Measured

- **Implementation** acquisition recipe · Suggested baseline Popularity, item co-visitation
- **Further reading** [www.kaggle.com / data](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset/data)
- **Access** Kaggle dataset · 304.720 MB
- **Split** Proposed last 14 days test, preceding 14 validation
- **Structure** 4 CSVs covering events, categories and item properties
- **Statistics** Views, add-to-cart and transactions. Report purchase-only results separately. No future catalogue data.
- **Evaluation** Recall@20 ↑ · Use time-aware item properties and a fixed candidate universe.
- **SHA-256** `5dc06173eaa4a4d3b0a5f6afc4daffb0218d95e409aaacba5fdaa0214eacf2a2`

```bash
kaggle datasets download -d retailrocket/ecommerce-dataset -p data/rocket --unzip
```

## 44 · P5 · BEIR / SciFact (`beir`)

[Source](https://github.com/beir-cellar/beir) · [Reference](https://github.com/beir-cellar/beir) · Measured

- **Implementation** acquisition recipe · Suggested baseline BM25, dense retrieval
- **Further reading** [arxiv.org / 2104.08663](https://arxiv.org/abs/2104.08663) · [arxiv.org / 2004.14974](https://arxiv.org/abs/2004.14974) · [huggingface.co / scifact](https://huggingface.co/datasets/BeIR/scifact)
- **Access** Direct download · 2.816 MB
- **Split** 809 train / 300 test queries
- **Structure** 1,109 queries in total
- **Statistics** SciFact starter subset only. Rank against all abstracts. Do not report as an aggregate BEIR score.
- **Evaluation** NDCG@10 ↑ · Use matching query IDs from qrels. Keep zero-shot and fine-tuned tracks separate.
- **SHA-256** `536e14446a0ba56ed1398ab1055f39fe852686ecad24a6306c80c490fa8e0165`

```bash
mkdir -p data/beir
curl -fL --retry 3 -o data/beir/scifact.zip 'https://public.ukp.informatik.tu-darmstadt.de/thakur/BEIR/datasets/scifact.zip'
```

## 45 · P5 · OGBN-Arxiv (`arxiv`)

[Source](https://ogb.stanford.edu/docs/nodeprop/) · [Reference](https://ogb.stanford.edu/docs/nodeprop/) · Published

- **Implementation** acquisition recipe · Suggested baseline MLP, GraphSAGE
- **Further reading** [arxiv.org / 2005.00687](https://arxiv.org/abs/2005.00687) · [ogb.stanford.edu / leader_nodeprop](https://ogb.stanford.edu/docs/leader_nodeprop/) · [github.com / ogb](https://github.com/snap-stanford/ogb)
- **Access** Optional Python package · OGB archive, check before fetching
- **Split** 90,941 train / 29,799 valid / 48,603 test
- **Structure** 128 features, 40 topics
- **Statistics** 1,166,243 directed citations. Train through 2017, validate 2018, test 2019 onward. Keep transductive results separate.
- **Evaluation** Accuracy ↑ · Use official temporal splits and record graph direction.

```bash
python -m pip install ogb && python -c "from ogb.nodeproppred import NodePropPredDataset; d=NodePropPredDataset(name='ogbn-arxiv',root='data/arxiv'); print(d.get_idx_split().keys())"
```

## 46 · P5 · ESC-50 (`esc`)

[Source](https://github.com/karolpiczak/ESC-50) · [Reference](https://github.com/karolpiczak/ESC-50) · File manifest checked

- **Implementation** acquisition recipe · Suggested baseline Log-mel + linear SVM
- **Further reading** [doi.org / 2733373.2806390](https://doi.org/10.1145/2733373.2806390)
- **Access** GitHub · Audio size unverified
- **Split** 5 folds of 400 clips
- **Structure** 50 classes, 40 examples each
- **Statistics** Five-second clips. Only metadata inspected. Check non-commercial terms and source licences.
- **Evaluation** Accuracy ↑ · Use five supplied folds to avoid source recording overlap.

```bash
mkdir -p data && git clone --depth 1 https://github.com/karolpiczak/ESC-50.git data/esc
```

## 47 · P5 · Speech Commands (`speech`)

[Source](https://www.tensorflow.org/datasets/catalog/speech_commands) · [Reference](https://www.tensorflow.org/datasets/catalog/speech_commands) · Published

- **Implementation** acquisition recipe · Suggested baseline Log-mel + CNN
- **Further reading** [arxiv.org / 1804.03209](https://arxiv.org/abs/1804.03209)
- **Access** Optional Python package · 2.37 GiB transfer, 8.17 GiB prepared
- **Split** 85,511 train / 10,102 validation / 4,890 test
- **Structure** 12 TFDS labels including silence and unknown
- **Statistics** This adapter differs from the original 35-word archive. Keep their scores separate.
- **Evaluation** Accuracy ↑ · Use the TensorFlow Datasets split and its label mapping.

```bash
python -m pip install tensorflow tensorflow-datasets && python -c "import tensorflow_datasets as t; print(t.load('speech_commands',data_dir='data/speech',with_info=True)[1].splits)"
```

## 48 · P5 · MVTec AD (`mvtec`)

[Source](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) · [Reference](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) · Published

- **Implementation** acquisition recipe · Suggested baseline PatchCore
- **Further reading** [openaccess.thecvf.com / Bergmann_MVTec_AD_--_A_Comprehensive_Real-World_Dataset_for_Unsupervised_Anomaly_CVPR_2019_paper.pdf](https://openaccess.thecvf.com/content_CVPR_2019/papers/Bergmann_MVTec_AD_--_A_Comprehensive_Real-World_Dataset_for_Unsupervised_Anomaly_CVPR_2019_paper.pdf) · [github.com / patchcore-inspection](https://github.com/amazon-science/patchcore-inspection)
- **Access** Provider page · Multi-GB, inspect publisher
- **Split** 3,629 train / 1,725 test
- **Structure** 15 categories with defect masks
- **Statistics** Use original AD, not AD 2. Start with bottle. Review non-commercial terms before use.
- **Evaluation** Image AUROC ↑ · Fit on normal training images only. Report pixel AUROC separately.

```text
Choose original MVTec AD and download the category or complete archive to data/mvtec/. Keep train, test and ground_truth directories.
```

## 49 · P5 · COCO 2017 (`coco`)

[Source](https://cocodataset.org/#download) · [Reference](https://cocodataset.org/#download) · Published

- **Implementation** acquisition recipe · Suggested baseline Faster R-CNN
- **Further reading** [arxiv.org / 1405.0312](https://arxiv.org/abs/1405.0312) · [github.com / cocoapi](https://github.com/cocodataset/cocoapi)
- **Access** Provider page · ~18 GB train + ~1 GB validation plus annotations
- **Split** 118,287 train / 5,000 validation
- **Structure** 80 object categories
- **Statistics** Start with val2017 and matching instances annotations. Use train2017 for training. Respect individual image rights.
- **Evaluation** COCO AP ↑ · Use COCOeval for bounding boxes and masks separately.

```text
Select 2017 Train images, 2017 Val images and 2017 Train/Val annotations. Save under data/coco/. Verify image IDs against instances_val2017.json.
```

## 50 · P5 · Criteo Click Logs (`click`)

[Source](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) · [Reference](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) · File manifest checked

- **Implementation** acquisition recipe · Suggested baseline Hashed logistic regression, DLRM
- **Further reading** [huggingface.co / CriteoClickLogs](https://huggingface.co/datasets/criteo/CriteoClickLogs) · [github.com / dlrm](https://github.com/facebookresearch/dlrm)
- **Access** Hugging Face · ~315 GB repository storage, subset varies
- **Split** Proposed days 1–22 train, 23 validation, 24 test
- **Structure** 13 numerical and 26 categorical features
- **Statistics** Hugging Face snapshot has 24 day partitions. Command gets one Parquet shard only. Use a separate full-scale track.
- **Evaluation** Log loss ↓ · Stream partitions in order. Fit categorical dictionaries on training only.

```bash
python -m pip install huggingface_hub && python -c "from huggingface_hub import hf_hub_download as f; print(f('criteo/CriteoClickLogs','data/day=2015-02-15/part-00015-99c339d5-fbac-4110-9dcf-75453a61a5c1.c000.snappy.parquet',repo_type='dataset',revision='e11d69ae913b16cdd7387706a2133def0fdc6ced',local_dir='data/click'))"
```
