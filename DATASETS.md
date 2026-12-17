# 🗺️ Machine learning dataset field guide

[Browse and search ↗](https://dmoliveira.github.io/bench-atlas/) · [Illustrated field map](https://dmoliveira.github.io/bench-atlas/field-map.svg) · [Download recipes](DOWNLOADS.md) · [Evaluation rules](BENCHMARKS.md) · [JSON catalogue](docs/manifest.json)

Choose a report for the source, steward, splits, task design, statistics and related work. ↑ means higher is better; ↓ means lower is better.

| Report | Domain | Task | Scale | Metric | Access |
|---|---|---|---|---|---|
| <img src="docs/datasets/cancer/thumb.webp" alt="" width="38" align="middle"> [Breast Cancer Wisconsin](docs/datasets/cancer/) | Health | Classification | 569 | ROC-AUC ↑ | Rust · 51.3 kB |
| <img src="docs/datasets/housing/thumb.webp" alt="" width="38" align="middle"> [California Housing](docs/datasets/housing/) | Property | Regression | 20,640 | RMSE ↓ | Rust · 1.42 MB |
| <img src="docs/datasets/concrete/thumb.webp" alt="" width="38" align="middle"> [Concrete Strength](docs/datasets/concrete/) | Engineering | Regression | 1,030 | RMSE ↓ | Rust · 34.4 kB |
| <img src="docs/datasets/bank/thumb.webp" alt="" width="38" align="middle"> [Bank Marketing](docs/datasets/bank/) | Banking | Classification | 45,211 | AP ↑ | Rust · 1.02 MB |
| <img src="docs/datasets/cover/thumb.webp" alt="" width="38" align="middle"> [Forest CoverType](docs/datasets/cover/) | Environment | Multiclass | 581,012 | Accuracy ↑ | Rust · 11.25 MB |
| <img src="docs/datasets/fraud/thumb.webp" alt="" width="38" align="middle"> [Credit Card Fraud](docs/datasets/fraud/) | Finance | Classification | 284,807 | AP ↑ | Rust · 69.16 MB |
| <img src="docs/datasets/fashion/thumb.webp" alt="" width="38" align="middle"> [Fashion-MNIST](docs/datasets/fashion/) | Retail | Vision | 70,000 | Accuracy ↑ | Rust · 30.88 MB |
| <img src="docs/datasets/movies/thumb.webp" alt="" width="38" align="middle"> [MovieLens 100K](docs/datasets/movies/) | Media | Recommendation | 100,000 ratings | RMSE ↓ | Rust · 4.92 MB |
| <img src="docs/datasets/bike/thumb.webp" alt="" width="38" align="middle"> [Bike Sharing](docs/datasets/bike/) | Transport | Forecasting | 17,379 hours | MAE ↓ | Rust · 280.0 kB |
| <img src="docs/datasets/ames/thumb.webp" alt="" width="38" align="middle"> [House Prices](docs/datasets/ames/) | Property | Regression | 1,460 | Log RMSE ↓ | Kaggle competition |
| <img src="docs/datasets/credit/thumb.webp" alt="" width="38" align="middle"> [Home Credit Default Risk](docs/datasets/credit/) | Lending | Classification | 308k applicants | ROC-AUC ↑ | Kaggle competition |
| <img src="docs/datasets/rossmann/thumb.webp" alt="" width="38" align="middle"> [Rossmann Store Sales](docs/datasets/rossmann/) | Retail | Forecasting | 1M rows | RMSPE ↓ | Kaggle competition |
| <img src="docs/datasets/mslr/thumb.webp" alt="" width="38" align="middle"> [MSLR-WEB10K](docs/datasets/mslr/) | Search | Ranking | 10k queries | NDCG@10 ↑ | Microsoft • licensed download |
| <img src="docs/datasets/ieee/thumb.webp" alt="" width="38" align="middle"> [IEEE-CIS Fraud](docs/datasets/ieee/) | Commerce | Classification | 591k train | ROC-AUC ↑ | Kaggle competition |
| <img src="docs/datasets/news/thumb.webp" alt="" width="38" align="middle"> [20 Newsgroups](docs/datasets/news/) | Media | Text | 18.8k documents | Macro-F1 ↑ | Rust · 14.46 MB |
| <img src="docs/datasets/santander/thumb.webp" alt="" width="38" align="middle"> [Santander Transactions](docs/datasets/santander/) | Banking | Classification | 200k train | ROC-AUC ↑ | Kaggle competition |
| <img src="docs/datasets/porto/thumb.webp" alt="" width="38" align="middle"> [Porto Seguro](docs/datasets/porto/) | Insurance | Classification | 595k train | Gini ↑ | Kaggle competition |
| <img src="docs/datasets/har/thumb.webp" alt="" width="38" align="middle"> [Human Activity Recognition](docs/datasets/har/) | Wearables | Multiclass | 10.3k windows | Macro-F1 ↑ | Rust · 61.01 MB |
| <img src="docs/datasets/imdb/thumb.webp" alt="" width="38" align="middle"> [IMDb Reviews](docs/datasets/imdb/) | Media | Text | 50k labelled | Accuracy ↑ | Rust · 84.13 MB |
| <img src="docs/datasets/cifar/thumb.webp" alt="" width="38" align="middle"> [CIFAR-10](docs/datasets/cifar/) | Vision | Vision | 60k images | Accuracy ↑ | Rust · 170.05 MB |
| <img src="docs/datasets/higgs/thumb.webp" alt="" width="38" align="middle"> [HIGGS](docs/datasets/higgs/) | Physics | Classification | 11M rows | ROC-AUC ↑ | Rust · 2.82 GB |
| <img src="docs/datasets/m5/thumb.webp" alt="" width="38" align="middle"> [M5 Forecasting](docs/datasets/m5/) | Retail | Forecasting | 30,490 series | WRMSSE ↓ | Kaggle competition |
| <img src="docs/datasets/otto/thumb.webp" alt="" width="38" align="middle"> [OTTO](docs/datasets/otto/) | Commerce | Recommendation | 12M+ sessions | Weighted Recall@20 ↑ | Kaggle competition |
| <img src="docs/datasets/digits/thumb.webp" alt="" width="38" align="middle"> [Digits](docs/datasets/digits/) | Vision | Clustering | 1,797 | ARI ↑ | Rust · 57.5 kB |
| <img src="docs/datasets/thyroid/thumb.webp" alt="" width="38" align="middle"> [AnnThyroid](docs/datasets/thyroid/) | Health | Anomaly detection | 7,200 | AP ↑ | Rust · 66.5 kB |
| <img src="docs/datasets/ecg/thumb.webp" alt="" width="38" align="middle"> [ECG5000](docs/datasets/ecg/) | Health | Signals | 5,000 beats | Macro-F1 ↑ | Rust · 10.61 MB |
| <img src="docs/datasets/mol/thumb.webp" alt="" width="38" align="middle"> [OGBG-MolHIV](docs/datasets/mol/) | Chemistry | Graphs | 41,127 molecules | ROC-AUC ↑ | Rust · 2.06 MB |
| <img src="docs/datasets/rel/thumb.webp" alt="" width="38" align="middle"> [RelBench Amazon](docs/datasets/rel/) | Commerce | Relational | Multiple tables | ROC-AUC ↑ | Rust · 7.46 GB |
| <img src="docs/datasets/amazon/thumb.webp" alt="" width="38" align="middle"> [Amazon Reviews 2023](docs/datasets/amazon/) | Commerce | Recommendation | 571M+ reviews | NDCG@10 ↑ | Rust · 94.44 MB |
| <img src="docs/datasets/cam/thumb.webp" alt="" width="38" align="middle"> [Camelyon17](docs/datasets/cam/) | Health | Vision | 455k+ patches | OOD accuracy ↑ | Rust · 10.66 GB |
| <img src="docs/datasets/rcv1/thumb.webp" alt="" width="38" align="middle"> [RCV1-v2](docs/datasets/rcv1/) | News | Multi-label | 804,414 docs | Micro-F1 ↑ | Rust · 655.07 MB |
| <img src="docs/datasets/energy/thumb.webp" alt="" width="38" align="middle"> [Energy Efficiency](docs/datasets/energy/) | Property | Multi-output | 768 | Per-target RMSE ↓ | Rust · 76.3 kB |
| <img src="docs/datasets/sift/thumb.webp" alt="" width="38" align="middle"> [SIFT1M](docs/datasets/sift/) | Search | Vector retrieval | 1M vectors | Recall@10 ↑ | Rust · 525.13 MB |
| <img src="docs/datasets/electricity/thumb.webp" alt="" width="38" align="middle"> [Electricity](docs/datasets/electricity/) | Australian energy | Online learning | 45,312 | Rolling accuracy ↑ | Rust · 3.09 MB |
| <img src="docs/datasets/adult/thumb.webp" alt="" width="38" align="middle"> [Adult Census Income](docs/datasets/adult/) | Demographics | Classification | 48,842 | ROC-AUC ↑ | Rust · 620.2 kB |
| <img src="docs/datasets/glove/thumb.webp" alt="" width="38" align="middle"> [GloVe-100](docs/datasets/glove/) | Language | Vector retrieval | 1,183,514 base | Recall@10 ↑ | Rust · 485.41 MB |
| <img src="docs/datasets/shuttle/thumb.webp" alt="" width="38" align="middle"> [Shuttle](docs/datasets/shuttle/) | Aerospace | Anomaly detection | 49,097 | AP ↑ | Rust · 332.9 kB |
| <img src="docs/datasets/veterans/thumb.webp" alt="" width="38" align="middle"> [Veterans Lung Cancer](docs/datasets/veterans/) | Health | Survival | 137 | C-index ↑ | Rust · 5.3 kB |
| <img src="docs/datasets/mnist/thumb.webp" alt="" width="38" align="middle"> [MNIST](docs/datasets/mnist/) | Vision | Dimensionality reduction | 70,000 | ARI ↑ | Rust · 127.89 MB |
| <img src="docs/datasets/uplift/thumb.webp" alt="" width="38" align="middle"> [Criteo Uplift v2.1](docs/datasets/uplift/) | Advertising | Causal inference | 13,979,592 | AUUC ↑ | Rust · 311.42 MB |
| <img src="docs/datasets/taxi/thumb.webp" alt="" width="38" align="middle"> [NYC Yellow Taxi](docs/datasets/taxi/) | Transport | Geospatial regression | 2,964,624 trips | MAE ↓ | Rust · 49.96 MB |
| <img src="docs/datasets/olist/thumb.webp" alt="" width="38" align="middle"> [Olist](docs/datasets/olist/) | Brazilian commerce | Relational classification | 99,441 orders | AP ↑ | Rust · 44.72 MB |
| <img src="docs/datasets/rocket/thumb.webp" alt="" width="38" align="middle"> [RetailRocket](docs/datasets/rocket/) | Commerce | Sequential recommendation | 2,756,101 events | Recall@20 ↑ | Rust · 304.72 MB |
| <img src="docs/datasets/beir/thumb.webp" alt="" width="38" align="middle"> [BEIR / SciFact](docs/datasets/beir/) | Search | Retrieval | 5,183 documents | NDCG@10 ↑ | Rust · 2.82 MB |
| <img src="docs/datasets/arxiv/thumb.webp" alt="" width="38" align="middle"> [OGBN-Arxiv](docs/datasets/arxiv/) | Science | Node classification | 169,343 papers | Accuracy ↑ | Rust · 83.06 MB |
| <img src="docs/datasets/esc/thumb.webp" alt="" width="38" align="middle"> [ESC-50](docs/datasets/esc/) | Audio | Sound classification | 2,000 clips | Accuracy ↑ | Rust · 645.83 MB |
| <img src="docs/datasets/speech/thumb.webp" alt="" width="38" align="middle"> [Speech Commands](docs/datasets/speech/) | Audio | Keyword spotting | 100,503 TFDS examples | Accuracy ↑ | Rust · 2.54 GB |
| <img src="docs/datasets/mvtec/thumb.webp" alt="" width="38" align="middle"> [MVTec AD](docs/datasets/mvtec/) | Manufacturing | Anomaly localisation | 5,354 images | Image AUROC ↑ | Rust · 5.26 GB |
| <img src="docs/datasets/coco/thumb.webp" alt="" width="38" align="middle"> [COCO 2017](docs/datasets/coco/) | Vision | Detection | 118,287 train | COCO AP ↑ | Rust · 20.41 GB |
| <img src="docs/datasets/click/thumb.webp" alt="" width="38" align="middle"> [Criteo Click Logs](docs/datasets/click/) | Advertising | Click prediction | 24 days | Log loss ↓ | Rust · 97.08 MB |
