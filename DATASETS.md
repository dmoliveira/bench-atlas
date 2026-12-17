# Dataset field guide

P1 has working loaders. P2 through P5 describe planned experiments. Follow each dataset link for terms and attribution.

## P1

Dataset | Size | Task | Metric | Protocol
---|---|---|---|---
[Breast Cancer Wisconsin](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) | 569 | Classification | ROC-AUC ↑ | Stratified split. Malignant is positive. Check probability estimates.
[California Housing](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) | 20,640 | Regression | RMSE ↓ | Random split. Géron edition with ocean proximity and missing bedrooms. Predict US dollars.
[Concrete Strength](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) | 1,030 | Regression | RMSE ↓ | Random split. Predict compressive strength in MPa from mix and age.
[Bank Marketing](https://archive.ics.uci.edu/dataset/222/bank+marketing) | 45,211 | Classification | AP ↑ | Stratified split. Exclude call duration because it is unknown before a call.
[House Prices](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data) | 1,460 | Regression | Log RMSE ↓ | Local holdout on labelled train.csv only. Drop Id. Requires competition access.
[Credit Card Fraud](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) | 284,807 | Classification | AP ↑ | Chronological holdout with timestamp ties kept together. Estimate rare-event precision.
[Forest CoverType](https://archive.ics.uci.edu/dataset/31/covertype) | 581,012 | Multiclass | Accuracy ↑ | Stratified split across seven cover types. Measure tree throughput.
[Fashion-MNIST](https://github.com/zalandoresearch/fashion-mnist) | 70,000 | Vision | Accuracy ↑ | Official 60k / 10k split. Use 784 raw pixels per image.
[MovieLens 100K](https://grouplens.org/datasets/movielens/100k/) | 100,000 ratings | Recommendation | RMSE ↓ | Official u1 split. Predict explicit ratings using training item means.
[Bike Sharing](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) | 17,379 hours | Forecasting | MAE ↓ | Time order. Calendar features only. Exclude realised weather and component counts.

## P2

Dataset | Size | Task | Metric | Protocol
---|---|---|---|---
[Home Credit Default Risk](https://www.kaggle.com/competitions/home-credit-default-risk) | 308k applicants | Classification | ROC-AUC ↑ | Split by applicant before joining credit histories.
[Santander Transactions](https://www.kaggle.com/competitions/santander-customer-transaction-prediction) | 200k train | Classification | ROC-AUC ↑ | Stratify folds and fit distribution features within each fold.
[Porto Seguro](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction) | 595k train | Classification | Gini ↑ | Track normalised Gini and handle missing-value codes.
[Rossmann Store Sales](https://www.kaggle.com/competitions/rossmann-store-sales) | 1M rows | Forecasting | RMSPE ↓ | Backtest the final six weeks. Exclude zero sales when scoring.
[IEEE-CIS Fraud](https://www.kaggle.com/competitions/ieee-fraud-detection) | 591k train | Classification | ROC-AUC ↑ | Join identity data by transaction and reserve future events.
[20 Newsgroups](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html) | 18.8k documents | Text | Macro-F1 ↑ | Use official split and strip headers, footers and quotes.
[IMDb Reviews](https://ai.stanford.edu/~amaas/data/sentiment/) | 50k labelled | Text | Accuracy ↑ | Use the supplied split. Fit vocabulary on training reviews.
[Human Activity Recognition](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) | 10.3k windows | Multiclass | Macro-F1 ↑ | Keep the official participant split.
[CIFAR-10](https://www.cs.toronto.edu/~kriz/cifar.html) | 60k images | Vision | Accuracy ↑ | Separate raw pixels and pretrained embeddings in reports.
[MSLR-WEB10K](https://www.microsoft.com/en-us/research/project/mslr/) | 10k queries | Ranking | NDCG@10 ↑ | Use provided folds and keep each query intact.

## P3

Dataset | Size | Task | Metric | Protocol
---|---|---|---|---
[HIGGS](https://archive.ics.uci.edu/dataset/280/higgs) | 11M rows | Classification | ROC-AUC ↑ | Reserve the last 500k observations as in the source study.
[M5 Forecasting](https://github.com/Mcompetitions/M5-methods) | 30,490 series | Forecasting | WRMSSE ↓ | Use the official hierarchy, weights and 28-day horizon.
[OTTO](https://github.com/otto-de/recsys-dataset) | 12M+ sessions | Recommendation | Weighted Recall@20 ↑ | Hold out session suffixes and score clicks, carts and orders.
[Amazon Reviews 2023](https://amazon-reviews-2023.github.io/) | 571M+ reviews | Recommendation | NDCG@10 ↑ | Start with one category and freeze time cut-offs and candidate sets.
[RelBench Amazon](https://github.com/stanford-star/relbench) | Multiple tables | Relational | ROC-AUC ↑ | Begin with user churn and enforce point-in-time joins.
[OGBG-MolHIV](https://ogb.stanford.edu/docs/graphprop/) | 41,127 molecules | Graphs | ROC-AUC ↑ | Use the scaffold split. Compare fingerprint and graph models separately.
[Camelyon17](https://wilds.stanford.edu/leaderboard/) | 455k+ patches | Vision | OOD accuracy ↑ | Evaluate on held-out hospitals. Declare pretraining.
[ECG5000](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) | 5,000 beats | Signals | Macro-F1 ↑ | Preserve supplied split and report per-class recall.
[AnnThyroid](https://github.com/Minqi824/ADBench) | 7,200 | Anomaly detection | AP ↑ | Keep labels hidden during unsupervised fitting.
[Digits](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html) | 1,797 | Clustering | ARI ↑ | Use labels only for scoring. Repeat clustering across seeds.

## P4

Dataset | Size | Task | Metric | Protocol
---|---|---|---|---
[RCV1-v2](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) | 804,414 docs | Multi-label | Micro-F1 ↑ | Tune thresholds on training folds. Never densify.
[Energy Efficiency](https://archive.ics.uci.edu/dataset/242/energy+efficiency) | 768 | Multi-output | Per-target RMSE ↓ | Group by building geometry. Preserve both outputs.
[Veterans Lung Cancer](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) | 137 | Survival | C-index ↑ | Preserve censoring. Fit encoders inside folds.
[Criteo Uplift v2.1](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) | 13,979,592 | Causal inference | AUUC ↑ | Exclude exposure from inputs. Stratify by assignment and outcome.
[SIFT1M](https://ann-benchmarks.com/) | 1M vectors | Vector retrieval | Recall@10 ↑ | Use Euclidean distance and provided exact neighbours. Record QPS and index bytes.
[GloVe-100](https://ann-benchmarks.com/) | 1,183,514 base | Vector retrieval | Recall@10 ↑ | Use angular distance and supplied ground truth. Record QPS and build time.
[Electricity](https://www.openml.org/d/151) | 45,312 | Online learning | Rolling accuracy ↑ | Preserve row order. Predict before updating each time.
[MNIST](https://www.openml.org/d/554) | 70,000 | Dimensionality reduction | ARI ↑ | Fit PCA and clustering on training only. Use labels solely for scoring.
[Shuttle](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets) | 49,097 | Anomaly detection | AP ↑ | Hide labels while fitting. Repeat across seeds.
[Adult Census Income](https://archive.ics.uci.edu/dataset/2/adult) | 48,842 | Classification | ROC-AUC ↑ | Report calibration and subgroup error rates with counts. Avoid individual decisions.

## P5

Dataset | Size | Task | Metric | Protocol
---|---|---|---|---
[COCO 2017](https://cocodataset.org/#download) | 118,287 train | Detection | COCO AP ↑ | Use COCOeval for bounding boxes and masks separately.
[MVTec AD](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) | 5,354 images | Anomaly localisation | Image AUROC ↑ | Fit on normal training images only. Report pixel AUROC separately.
[ESC-50](https://github.com/karolpiczak/ESC-50) | 2,000 clips | Sound classification | Accuracy ↑ | Use five supplied folds to avoid source recording overlap.
[Speech Commands](https://www.tensorflow.org/datasets/catalog/speech_commands) | 100,503 TFDS examples | Keyword spotting | Accuracy ↑ | Use the TensorFlow Datasets split and its label mapping.
[NYC Yellow Taxi](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) | 2,964,624 trips | Geospatial regression | MAE ↓ | Predict duration at pickup. Remove drop-off time and all post-trip values from features.
[Olist](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) | 99,441 orders | Relational classification | AP ↑ | Predict late delivery at purchase. Use known-at-order features and completed historical labels only.
[RetailRocket](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) | 2,756,101 events | Sequential recommendation | Recall@20 ↑ | Use time-aware item properties and a fixed candidate universe.
[Criteo Click Logs](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) | 24 days | Click prediction | Log loss ↓ | Stream partitions in order. Fit categorical dictionaries on training only.
[BEIR / SciFact](https://github.com/beir-cellar/beir) | 5,183 documents | Retrieval | NDCG@10 ↑ | Use matching query IDs from qrels. Keep zero-shot and fine-tuned tracks separate.
[OGBN-Arxiv](https://ogb.stanford.edu/docs/nodeprop/) | 169,343 papers | Node classification | Accuracy ↑ | Use official temporal splits and record graph direction.
