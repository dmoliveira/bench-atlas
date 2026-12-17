# 🧪 Implementation queue

Workloads are ranked within five phases. Run `make access` to check your cache and account requirements in the same order. A full check covers every byte of the selected edition. A registry pin has a published checksum and a live endpoint check. See [download instructions and transfer limits](DOWNLOADS.md).

| Rank | Phase | Dataset | Suggested baseline | Acquisition | Local reference |
|---:|---|---|---|---|---|
| 1 | P1 | [Breast Cancer Wisconsin](docs/datasets/cancer/) | Logistic regression | Full check | Extra Trees |
| 2 | P1 | [California Housing](docs/datasets/housing/) | Extra Trees | Full check | Extra Trees |
| 3 | P1 | [Concrete Strength](docs/datasets/concrete/) | Ridge, Extra Trees | Full check | Extra Trees |
| 4 | P1 | [Bank Marketing](docs/datasets/bank/) | Logistic regression, CatBoost | Full check | Extra Trees |
| 5 | P1 | [Forest CoverType](docs/datasets/cover/) | Random forest, LightGBM | Full check | Extra Trees |
| 6 | P1 | [Credit Card Fraud](docs/datasets/fraud/) | Class-weighted logistic regression | Full check | Extra Trees |
| 7 | P1 | [Fashion-MNIST](docs/datasets/fashion/) | Extra Trees, small CNN | Full check | Extra Trees |
| 8 | P1 | [MovieLens 100K](docs/datasets/movies/) | Item mean, biased SVD | Full check | 2 Rust baselines · Item mean (Python) |
| 9 | P1 | [Bike Sharing](docs/datasets/bike/) | Seasonal naive, histogram boosting | Full check | Extra Trees |
| 10 | P1 | [House Prices](docs/datasets/ames/) | Elastic net, CatBoost | Kaggle competition | Fixture only |
| 11 | P2 | [Home Credit Default Risk](docs/datasets/credit/) | Aggregations + LightGBM | Kaggle competition | Pending |
| 12 | P2 | [Rossmann Store Sales](docs/datasets/rossmann/) | Seasonal naive, entity embeddings | Kaggle competition | Pending |
| 13 | P2 | [MSLR-WEB10K](docs/datasets/mslr/) | LambdaMART | Microsoft • licensed download | Pending |
| 14 | P2 | [IEEE-CIS Fraud](docs/datasets/ieee/) | Time-aware LightGBM | Kaggle competition | Pending |
| 15 | P2 | [20 Newsgroups](docs/datasets/news/) | TF-IDF + linear SVM | Full check | 3 Rust baselines |
| 16 | P2 | [Santander Transactions](docs/datasets/santander/) | Logistic regression, LightGBM | Kaggle competition | Pending |
| 17 | P2 | [Porto Seguro](docs/datasets/porto/) | LightGBM | Kaggle competition | Pending |
| 18 | P2 | [Human Activity Recognition](docs/datasets/har/) | Standardised SVM | Full check | 4 Rust baselines |
| 19 | P2 | [IMDb Reviews](docs/datasets/imdb/) | TF-IDF + logistic regression | Full check | 3 Rust baselines |
| 20 | P2 | [CIFAR-10](docs/datasets/cifar/) | Small CNN, linear probe | Full check | Pending |
| 21 | P3 | [HIGGS](docs/datasets/higgs/) | Histogram boosting | Registry pin | Pending |
| 22 | P3 | [M5 Forecasting](docs/datasets/m5/) | Seasonal naive, pooled LightGBM | Kaggle competition | Pending |
| 23 | P3 | [OTTO](docs/datasets/otto/) | Co-visitation + ranker | Kaggle competition | Pending |
| 24 | P3 | [Digits](docs/datasets/digits/) | K-means++ and random initialisation | Full check | 2 Rust baselines |
| 25 | P3 | [AnnThyroid](docs/datasets/thyroid/) | Isolation Forest | Full check | Pending |
| 26 | P3 | [ECG5000](docs/datasets/ecg/) | 1-NN with DTW | Full check | Pending |
| 27 | P3 | [OGBG-MolHIV](docs/datasets/mol/) | Fingerprint forest, GIN | Full check | Pending |
| 28 | P3 | [RelBench Amazon](docs/datasets/rel/) | Point-in-time features + GBDT | Registry pin | Pending |
| 29 | P3 | [Amazon Reviews 2023](docs/datasets/amazon/) | Popularity, item similarity | Full check | Pending |
| 30 | P3 | [Camelyon17](docs/datasets/cam/) | DenseNet121 | Registry pin | Pending |
| 31 | P4 | [RCV1-v2](docs/datasets/rcv1/) | One-vs-rest SGD | Full check | Pending |
| 32 | P4 | [Energy Efficiency](docs/datasets/energy/) | Multi-output ridge, forest | Full check | Pending |
| 33 | P4 | [SIFT1M](docs/datasets/sift/) | Exact kNN vs HNSW | Full check | Pending |
| 34 | P4 | [Electricity](docs/datasets/electricity/) | Persistence, incremental SGD | Full check | Pending |
| 35 | P4 | [Adult Census Income](docs/datasets/adult/) | Logistic regression, CatBoost | Full check | Pending |
| 36 | P4 | [GloVe-100](docs/datasets/glove/) | Exact cosine vs HNSW | Full check | Pending |
| 37 | P4 | [Shuttle](docs/datasets/shuttle/) | Isolation Forest | Full check | Pending |
| 38 | P4 | [Veterans Lung Cancer](docs/datasets/veterans/) | Cox proportional hazards | Full check | Pending |
| 39 | P4 | [MNIST](docs/datasets/mnist/) | PCA + K-means | Full check | Pending |
| 40 | P4 | [Criteo Uplift v2.1](docs/datasets/uplift/) | Two-model logistic regression | Full check | Pending |
| 41 | P5 | [NYC Yellow Taxi](docs/datasets/taxi/) | Median by pickup zone, GBDT | Full check | Pending |
| 42 | P5 | [Olist](docs/datasets/olist/) | Temporal logistic regression | Full check | Pending |
| 43 | P5 | [RetailRocket](docs/datasets/rocket/) | Popularity, item co-visitation | Full check | Pending |
| 44 | P5 | [BEIR / SciFact](docs/datasets/beir/) | BM25, dense retrieval | Full check | Pending |
| 45 | P5 | [OGBN-Arxiv](docs/datasets/arxiv/) | MLP, GraphSAGE | Full check | Pending |
| 46 | P5 | [ESC-50](docs/datasets/esc/) | Log-mel + linear SVM | Full check | Pending |
| 47 | P5 | [Speech Commands](docs/datasets/speech/) | Log-mel + CNN | Registry pin | Pending |
| 48 | P5 | [MVTec AD](docs/datasets/mvtec/) | PatchCore | Registry pin | Pending |
| 49 | P5 | [COCO 2017](docs/datasets/coco/) | Faster R-CNN | Registry pin | Pending |
| 50 | P5 | [Criteo Click Logs](docs/datasets/click/) | Hashed logistic regression, DLRM | Full check | Pending |

## Synthetic specifications

These 15 planned experiments are distinct from the provider catalogue. Match random streams (PCG64, seeds 42, 43, 44), start with the smallest case, and budget for copies and outputs before scaling.

| ID | Test | Levels | Generation | Validation |
|---|---|---|---|---|
| S01 | Row scaling | 1000,10000,100000,1000000,10000000,100000000 | Generate 32 float32 normal columns in seeded blocks with fixed logistic weights. | Match class balance and report rows/s, peak RSS and allocation failures. |
| S02 | Feature scaling | 10,100,1000,10000,100000 | Keep 10000 rows and 5 informative features, append independent noise. | Check feature count, fit time and AP degradation. |
| S03 | Sparse matrices | 90,99,99.9,99.99,99.999 percent zeros | Generate CSR with unique sampled columns per row at 10000 by 10000. | Compare sparse dot with dense on a small slice. Log nonzero count and memory. |
| S04 | Imbalance | 1:10,1:100,1:1000,1:10000,1:100000 | Generate class-conditional normals with exact quotas. Scale rows for at least 100 positives. | Stratify before weighting. Record prevalence, AP and recall at fixed precision. |
| S05 | Missingness | 0,10,30,50,70,90 percent | Mask cells after retaining a clean test copy. Start with missing completely at random. | Train-only imputation. Record masked-cell RMSE and downstream loss. |
| S06 | Multiclass | 2,10,100,1000,10000 | Sample equal classes around seeded 32D centroids. At least 20 samples per class. | Check probabilities sum to one, macro-F1 and batch memory. |
| S07 | Collinearity | 0,0.9,0.99,0.9999,1 | Mix independent Gaussian columns with a common factor. Add an exact duplicate at 1. | Record condition number, rank and relative prediction error versus SVD. |
| S08 | Precision | float32,float64,scale 1e-8 to 1e8 | Rescale a fixed linear regression matrix by powers of ten and adjust known weights. | Compare residuals with float64 reference. Count NaN and Inf. |
| S09 | Label noise | 0,5,10,20,30,50 percent | Flip exact quotas of binary train labels. Test labels stay clean. | Report accuracy loss against clean fit and actual flips. |
| S10 | Cardinality | 10,100,1000,10000,100000,1000000 | Generate categorical codes with uniform and Zipf frequencies. Reserve unseen categories. | Track vocabulary size, unknown handling and encoded bytes. |
| S11 | Cluster geometry | blobs,moons,rings,spirals | Use make_blobs, make_moons, make_circles and two noisy polar spirals. | Score ARI, NMI and runtime. Keep labels hidden while fitting. |
| S12 | Drift | sudden,gradual,recurring | Rotate a binary hyperplane at 50 percent, over 20 percent, or in alternating periods. | Predict then learn. Report rolling error and recovery delay. |
| S13 | Vector search | 64,128,256,512,768,1024,4096 | Generate unit vectors and disjoint queries. Compute blocked exact cosine neighbours. | Report recall at 10, p95 latency, index bytes and build seconds. |
| S14 | Thread scaling | 1,2,4,8,physical maximum | Reuse fixed S01 inputs. Vary one thread pool at a time, cap at machine capacity. | Record actual workers, speed-up, efficiency and output parity. |
| S15 | Memory pressure | in-memory,chunked,memory-mapped | Reuse identical rows and order with varying batch sizes under a preflight memory budget. | Check sample counts, numerical equivalence and peak RSS. Skip unsafe allocations. |
