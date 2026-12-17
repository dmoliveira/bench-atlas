# Implementation queue

Catalogue IDs are stable. Work in rank order within each phase. Skip gated work with a reason and continue.

Rank | Phase | Dataset | Suggested baseline | State
---:|---|---|---|---
1 | P1 | [Breast Cancer Wisconsin](https://archive.ics.uci.edu/dataset/17/breast+cancer+wisconsin+diagnostic) | Logistic regression | measured baseline
2 | P1 | [California Housing](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) | Extra Trees | measured baseline
3 | P1 | [Concrete Strength](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength) | Ridge, Extra Trees | measured baseline
4 | P1 | [Bank Marketing](https://archive.ics.uci.edu/dataset/222/bank+marketing) | Logistic regression, CatBoost | measured baseline
5 | P1 | [Forest CoverType](https://archive.ics.uci.edu/dataset/31/covertype) | Random forest, LightGBM | measured baseline
6 | P1 | [Credit Card Fraud](https://www.kaggle.com/datasets/mlg-ulb/creditcardfraud) | Class-weighted logistic regression | measured baseline
7 | P1 | [Fashion-MNIST](https://github.com/zalandoresearch/fashion-mnist) | Extra Trees, small CNN | measured baseline
8 | P1 | [MovieLens 100K](https://grouplens.org/datasets/movielens/100k/) | Item mean, biased SVD | measured baseline
9 | P1 | [Bike Sharing](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) | Seasonal naive, histogram boosting | measured baseline
10 | P1 | [House Prices](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data) | Elastic net, CatBoost | fixture only
11 | P2 | [Home Credit Default Risk](https://www.kaggle.com/competitions/home-credit-default-risk) | Aggregations + LightGBM | acquisition recipe
12 | P2 | [Rossmann Store Sales](https://www.kaggle.com/competitions/rossmann-store-sales) | Seasonal naive, entity embeddings | acquisition recipe
13 | P2 | [MSLR-WEB10K](https://www.microsoft.com/en-us/research/project/mslr/) | LambdaMART | acquisition recipe
14 | P2 | [IEEE-CIS Fraud](https://www.kaggle.com/competitions/ieee-fraud-detection) | Time-aware LightGBM | acquisition recipe
15 | P2 | [20 Newsgroups](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html) | TF-IDF + linear SVM | acquisition recipe
16 | P2 | [Santander Transactions](https://www.kaggle.com/competitions/santander-customer-transaction-prediction) | Logistic regression, LightGBM | acquisition recipe
17 | P2 | [Porto Seguro](https://www.kaggle.com/competitions/porto-seguro-safe-driver-prediction) | LightGBM | acquisition recipe
18 | P2 | [Human Activity Recognition](https://archive.ics.uci.edu/dataset/240/human+activity+recognition+using+smartphones) | Standardised SVM | acquisition recipe
19 | P2 | [IMDb Reviews](https://ai.stanford.edu/~amaas/data/sentiment/) | TF-IDF + logistic regression | acquisition recipe
20 | P2 | [CIFAR-10](https://www.cs.toronto.edu/~kriz/cifar.html) | Small CNN, linear probe | acquisition recipe
21 | P3 | [HIGGS](https://archive.ics.uci.edu/dataset/280/higgs) | Histogram boosting | acquisition recipe
22 | P3 | [M5 Forecasting](https://github.com/Mcompetitions/M5-methods) | Seasonal naive, pooled LightGBM | acquisition recipe
23 | P3 | [OTTO](https://github.com/otto-de/recsys-dataset) | Co-visitation + ranker | acquisition recipe
24 | P3 | [Digits](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html) | K-means++ | acquisition recipe
25 | P3 | [AnnThyroid](https://github.com/Minqi824/ADBench) | Isolation Forest | acquisition recipe
26 | P3 | [ECG5000](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) | 1-NN with DTW | acquisition recipe
27 | P3 | [OGBG-MolHIV](https://ogb.stanford.edu/docs/graphprop/) | Fingerprint forest, GIN | acquisition recipe
28 | P3 | [RelBench Amazon](https://github.com/stanford-star/relbench) | Point-in-time features + GBDT | acquisition recipe
29 | P3 | [Amazon Reviews 2023](https://amazon-reviews-2023.github.io/) | Popularity, item similarity | acquisition recipe
30 | P3 | [Camelyon17](https://wilds.stanford.edu/leaderboard/) | DenseNet121 | acquisition recipe
31 | P4 | [RCV1-v2](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) | One-vs-rest SGD | acquisition recipe
32 | P4 | [Energy Efficiency](https://archive.ics.uci.edu/dataset/242/energy+efficiency) | Multi-output ridge, forest | acquisition recipe
33 | P4 | [SIFT1M](https://ann-benchmarks.com/) | Exact kNN vs HNSW | acquisition recipe
34 | P4 | [Electricity](https://www.openml.org/d/151) | Persistence, incremental SGD | acquisition recipe
35 | P4 | [Adult Census Income](https://archive.ics.uci.edu/dataset/2/adult) | Logistic regression, CatBoost | acquisition recipe
36 | P4 | [GloVe-100](https://ann-benchmarks.com/) | Exact cosine vs HNSW | acquisition recipe
37 | P4 | [Shuttle](https://github.com/Minqi824/ADBench/tree/main/adbench/datasets) | Isolation Forest | acquisition recipe
38 | P4 | [Veterans Lung Cancer](https://scikit-survival.readthedocs.io/en/stable/api/generated/sksurv.datasets.load_veterans_lung_cancer.html) | Cox proportional hazards | acquisition recipe
39 | P4 | [MNIST](https://www.openml.org/d/554) | PCA + K-means | acquisition recipe
40 | P4 | [Criteo Uplift v2.1](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) | Two-model logistic regression | acquisition recipe
41 | P5 | [NYC Yellow Taxi](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) | Median by pickup zone, GBDT | acquisition recipe
42 | P5 | [Olist](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) | Temporal logistic regression | acquisition recipe
43 | P5 | [RetailRocket](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) | Popularity, item co-visitation | acquisition recipe
44 | P5 | [BEIR / SciFact](https://github.com/beir-cellar/beir) | BM25, dense retrieval | acquisition recipe
45 | P5 | [OGBN-Arxiv](https://ogb.stanford.edu/docs/nodeprop/) | MLP, GraphSAGE | acquisition recipe
46 | P5 | [ESC-50](https://github.com/karolpiczak/ESC-50) | Log-mel + linear SVM | acquisition recipe
47 | P5 | [Speech Commands](https://www.tensorflow.org/datasets/catalog/speech_commands) | Log-mel + CNN | acquisition recipe
48 | P5 | [MVTec AD](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) | PatchCore | acquisition recipe
49 | P5 | [COCO 2017](https://cocodataset.org/#download) | Faster R-CNN | acquisition recipe
50 | P5 | [Criteo Click Logs](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) | Hashed logistic regression, DLRM | acquisition recipe

## Synthetic specifications

Use NumPy PCG64 seeds 42, 43 and 44. Start with the smallest safe case. Pre-compute peak bytes for inputs, copies and outputs before scaling. These are planned generators.

ID | Test | Levels | Generation | Check
---|---|---|---|---
S01 | Row scaling | 1000,10000,100000,1000000,10000000,100000000 | Generate 32 float32 normal columns in seeded blocks with fixed logistic weights. | Match class balance and report rows/s, peak RSS and allocation failures.
S02 | Feature scaling | 10,100,1000,10000,100000 | Keep 10000 rows and 5 informative features, append independent noise. | Check feature count, fit time and AP degradation.
S03 | Sparse matrices | 90,99,99.9,99.99,99.999 percent zeros | Generate CSR with unique sampled columns per row at 10000 by 10000. | Compare sparse dot with dense on a small slice. Log nonzero count and memory.
S04 | Imbalance | 1:10,1:100,1:1000,1:10000,1:100000 | Generate class-conditional normals with exact quotas. Scale rows for at least 100 positives. | Stratify before weighting. Record prevalence, AP and recall at fixed precision.
S05 | Missingness | 0,10,30,50,70,90 percent | Mask cells after retaining a clean test copy. Start with missing completely at random. | Train-only imputation. Record masked-cell RMSE and downstream loss.
S06 | Multiclass | 2,10,100,1000,10000 | Sample equal classes around seeded 32D centroids. At least 20 samples per class. | Check probabilities sum to one, macro-F1 and batch memory.
S07 | Collinearity | 0,0.9,0.99,0.9999,1 | Mix independent Gaussian columns with a common factor. Add an exact duplicate at 1. | Record condition number, rank and relative prediction error versus SVD.
S08 | Precision | float32,float64,scale 1e-8 to 1e8 | Rescale a fixed linear regression matrix by powers of ten and adjust known weights. | Compare residuals with float64 reference. Count NaN and Inf.
S09 | Label noise | 0,5,10,20,30,50 percent | Flip exact quotas of binary train labels. Test labels stay clean. | Report accuracy loss against clean fit and actual flips.
S10 | Cardinality | 10,100,1000,10000,100000,1000000 | Generate categorical codes with uniform and Zipf frequencies. Reserve unseen categories. | Track vocabulary size, unknown handling and encoded bytes.
S11 | Cluster geometry | blobs,moons,rings,spirals | Use make_blobs, make_moons, make_circles and two noisy polar spirals. | Score ARI, NMI and runtime. Keep labels hidden while fitting.
S12 | Drift | sudden,gradual,recurring | Rotate a binary hyperplane at 50 percent, over 20 percent, or in alternating periods. | Predict then learn. Report rolling error and recovery delay.
S13 | Vector search | 64,128,256,512,768,1024,4096 | Generate unit vectors and disjoint queries. Compute blocked exact cosine neighbours. | Report recall at 10, p95 latency, index bytes and build seconds.
S14 | Thread scaling | 1,2,4,8,physical maximum | Reuse fixed S01 inputs. Vary one thread pool at a time, cap at machine capacity. | Record actual workers, speed-up, efficiency and output parity.
S15 | Memory pressure | in-memory,chunked,memory-mapped | Reuse identical rows and order with varying batch sizes under a preflight memory budget. | Check sample counts, numerical equivalence and peak RSS. Skip unsafe allocations.
