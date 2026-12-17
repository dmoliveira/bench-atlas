# 🗺️ Machine learning dataset field guide

[Browse and search ↗](https://dmoliveira.github.io/bench-atlas/) · [Download recipes](DOWNLOADS.md) · [Evaluation rules](BENCHMARKS.md) · [JSON catalogue](docs/manifest.json)

Choose a report for the source, steward, splits, task design, statistics and related work. ↑ means higher is better; ↓ means lower is better.

| Report | Domain | Task | Scale | Metric | Access |
|---|---|---|---|---|---|
| [Breast Cancer Wisconsin](docs/datasets/cancer/) | Health | Classification | 569 | ROC-AUC ↑ | Rust · 51.3 kB |
| [California Housing](docs/datasets/housing/) | Property | Regression | 20,640 | RMSE ↓ | Rust · 1.42 MB |
| [Concrete Strength](docs/datasets/concrete/) | Engineering | Regression | 1,030 | RMSE ↓ | Rust · 34.4 kB |
| [Bank Marketing](docs/datasets/bank/) | Banking | Classification | 45,211 | AP ↑ | Rust · 1.02 MB |
| [Forest CoverType](docs/datasets/cover/) | Environment | Multiclass | 581,012 | Accuracy ↑ | Rust · 11.25 MB |
| [Credit Card Fraud](docs/datasets/fraud/) | Finance | Classification | 284,807 | AP ↑ | Rust · 69.16 MB |
| [Fashion-MNIST](docs/datasets/fashion/) | Retail | Vision | 70,000 | Accuracy ↑ | Rust · 30.88 MB |
| [MovieLens 100K](docs/datasets/movies/) | Media | Recommendation | 100,000 ratings | RMSE ↓ | Rust · 4.92 MB |
| [Bike Sharing](docs/datasets/bike/) | Transport | Forecasting | 17,379 hours | MAE ↓ | Rust · 280.0 kB |
| [House Prices](docs/datasets/ames/) | Property | Regression | 1,460 | Log RMSE ↓ | Kaggle competition |
| [Home Credit Default Risk](docs/datasets/credit/) | Lending | Classification | 308k applicants | ROC-AUC ↑ | Kaggle competition |
| [Rossmann Store Sales](docs/datasets/rossmann/) | Retail | Forecasting | 1M rows | RMSPE ↓ | Kaggle competition |
| [MSLR-WEB10K](docs/datasets/mslr/) | Search | Ranking | 10k queries | NDCG@10 ↑ | Microsoft • manual |
| [IEEE-CIS Fraud](docs/datasets/ieee/) | Commerce | Classification | 591k train | ROC-AUC ↑ | Kaggle competition |
| [20 Newsgroups](docs/datasets/news/) | Media | Text | 18.8k documents | Macro-F1 ↑ | scikit-learn download |
| [Santander Transactions](docs/datasets/santander/) | Banking | Classification | 200k train | ROC-AUC ↑ | Kaggle competition |
| [Porto Seguro](docs/datasets/porto/) | Insurance | Classification | 595k train | Gini ↑ | Kaggle competition |
| [Human Activity Recognition](docs/datasets/har/) | Wearables | Multiclass | 10.3k windows | Macro-F1 ↑ | Rust · 61.01 MB |
| [IMDb Reviews](docs/datasets/imdb/) | Media | Text | 50k labelled | Accuracy ↑ | Direct download |
| [CIFAR-10](docs/datasets/cifar/) | Vision | Vision | 60k images | Accuracy ↑ | Direct download |
| [HIGGS](docs/datasets/higgs/) | Physics | Classification | 11M rows | ROC-AUC ↑ | Direct download |
| [M5 Forecasting](docs/datasets/m5/) | Retail | Forecasting | 30,490 series | WRMSSE ↓ | Kaggle competition |
| [OTTO](docs/datasets/otto/) | Commerce | Recommendation | 12M+ sessions | Weighted Recall@20 ↑ | Kaggle competition |
| [Digits](docs/datasets/digits/) | Vision | Clustering | 1,797 | ARI ↑ | scikit-learn built in |
| [AnnThyroid](docs/datasets/thyroid/) | Health | Anomaly detection | 7,200 | AP ↑ | Rust · 66.5 kB |
| [ECG5000](docs/datasets/ecg/) | Health | Signals | 5,000 beats | Macro-F1 ↑ | Rust · 10.61 MB |
| [OGBG-MolHIV](docs/datasets/mol/) | Chemistry | Graphs | 41,127 molecules | ROC-AUC ↑ | Rust · 2.06 MB |
| [RelBench Amazon](docs/datasets/rel/) | Commerce | Relational | Multiple tables | ROC-AUC ↑ | RelBench v3 |
| [Amazon Reviews 2023](docs/datasets/amazon/) | Commerce | Recommendation | 571M+ reviews | NDCG@10 ↑ | Direct download |
| [Camelyon17](docs/datasets/cam/) | Health | Vision | 455k+ patches | OOD accuracy ↑ | WILDS v1.0 data |
| [RCV1-v2](docs/datasets/rcv1/) | News | Multi-label | 804,414 docs | Micro-F1 ↑ | scikit-learn |
| [Energy Efficiency](docs/datasets/energy/) | Property | Multi-output | 768 | Per-target RMSE ↓ | Rust · 76.3 kB |
| [SIFT1M](docs/datasets/sift/) | Search | Vector retrieval | 1M vectors | Recall@10 ↑ | Direct download |
| [Electricity](docs/datasets/electricity/) | Australian energy | Online learning | 45,312 | Rolling accuracy ↑ | scikit-learn |
| [Adult Census Income](docs/datasets/adult/) | Demographics | Classification | 48,842 | ROC-AUC ↑ | Rust · 620.2 kB |
| [GloVe-100](docs/datasets/glove/) | Language | Vector retrieval | 1,183,514 base | Recall@10 ↑ | Direct download |
| [Shuttle](docs/datasets/shuttle/) | Aerospace | Anomaly detection | 49,097 | AP ↑ | Rust · 332.9 kB |
| [Veterans Lung Cancer](docs/datasets/veterans/) | Health | Survival | 137 | C-index ↑ | Optional Python package |
| [MNIST](docs/datasets/mnist/) | Vision | Dimensionality reduction | 70,000 | ARI ↑ | scikit-learn |
| [Criteo Uplift v2.1](docs/datasets/uplift/) | Advertising | Causal inference | 13,979,592 | AUUC ↑ | Direct download |
| [NYC Yellow Taxi](docs/datasets/taxi/) | Transport | Geospatial regression | 2,964,624 trips | MAE ↓ | Rust · 49.96 MB |
| [Olist](docs/datasets/olist/) | Brazilian commerce | Relational classification | 99,441 orders | AP ↑ | Rust · 44.72 MB |
| [RetailRocket](docs/datasets/rocket/) | Commerce | Sequential recommendation | 2,756,101 events | Recall@20 ↑ | Rust · 304.72 MB |
| [BEIR / SciFact](docs/datasets/beir/) | Search | Retrieval | 5,183 documents | NDCG@10 ↑ | Rust · 2.82 MB |
| [OGBN-Arxiv](docs/datasets/arxiv/) | Science | Node classification | 169,343 papers | Accuracy ↑ | Optional Python package |
| [ESC-50](docs/datasets/esc/) | Audio | Sound classification | 2,000 clips | Accuracy ↑ | GitHub |
| [Speech Commands](docs/datasets/speech/) | Audio | Keyword spotting | 100,503 TFDS examples | Accuracy ↑ | Optional Python package |
| [MVTec AD](docs/datasets/mvtec/) | Manufacturing | Anomaly localisation | 5,354 images | Image AUROC ↑ | Provider page |
| [COCO 2017](docs/datasets/coco/) | Vision | Detection | 118,287 train | COCO AP ↑ | Provider page |
| [Criteo Click Logs](docs/datasets/click/) | Advertising | Click prediction | 24 days | Log loss ↓ | Hugging Face |
