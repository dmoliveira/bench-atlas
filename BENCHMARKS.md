# Benchmark protocol

## What counts as a comparison

| Track | Hold fixed | Report |
|---|---|---|
| Correctness | Inputs, estimator semantics, seed, dtype and stopping criteria | Output tolerance, convergence and numerical failures |
| Efficiency | Algorithm, split, representation, hardware and threads | Loading, transformation, fit, score, serialisation and peak memory separately |
| Model quality | Training budget, validation split, tuning trials and compute | Held-out metric with variation across seeds |
| Competition | Official data version, scoring code and submission rules | Public and private results separately, including use of external data and ensembles |

Python and Rust should consume the same saved row or entity IDs. Use identical missing-value policies and feature dictionaries. Benchmark end-to-end pipelines separately from precomputed arrays. Compare with scikit-learn, XGBoost, LightGBM and CatBoost where applicable. Include Polars and DuckDB for transforms, Surprise or implicit for recommenders, FAISS or HNSW for neighbours and River for streaming. Check supported versions before selecting a baseline.

Run one untimed warm-up followed by at least five measured runs in fresh processes for fit and memory. Use repeated request batches for latency percentiles. Report machine, OS, toolchain, exact dependencies, build flags, accelerator, thread pools, batch size and cold versus warm cache. Use release builds for Rust. Compare one thread and matched all-core configurations. Record median, dispersion, p50/p95/p99 inference latency, throughput, peak RSS, model size and failures. Never mix CPU and GPU rankings. The existing seconds field combines steps and is unsuitable for speed-up claims.

For quality, keep official splits fixed and vary stochastic training seeds. Otherwise use temporal, grouped or stratified folds as appropriate. Fit transforms only on training rows. Tune on validation. For AP use average precision, not trapezoidal PR area. Report target units and prevalence. Store raw fold metrics. Avoid pooling raw scores across incompatible tasks. Compare within-task ranks and quality versus cost frontiers.

## External reference points

These are contextual published results. Reproduce their entire protocols before treating any number as a direct target. Live leaderboards may change.

| Task | Published reference | Comparability check |
|---|---|---|
| [MovieLens 100K](https://surpriselib.com/) | SVD RMSE 0.934, SVD++ 0.919 | Surprise averages five folds. Atlas uses u1 and an item mean. |
| [Bike demand](https://scikit-learn.org/stable/auto_examples/applications/plot_time_series_lagged_features.html) | Histogram boosting example MAPE 0.368 ± 0.072 | Lagged features and time folds differ from the calendar-only MAE run. |
| [MolHIV](https://ogb.stanford.edu/docs/leader_graphprop/) | Multi-RF Fusion + Multi-GNN test ROC-AUC 0.8476 | Match scaffold indices, graph features and ensemble budget. |
| [Camelyon17](https://wilds.stanford.edu/leaderboard/) | DenseNet121 with augmentation 82.0% test accuracy, pretrained CLIP ViT-L 96.5% | Match hospitals, augmentation and pretraining policy. |
| [M5](https://github.com/Mcompetitions/M5-methods) | Organisers provide winner code, scores, forecasts and baselines | Reproduce weights across 42,840 series before comparing WRMSSE. |

## Risks already observed

- Concrete has 25 exact repeated prepared rows and six test matches with training. Add a formulation-grouped challenge alongside the seeded reference split.
- Bank and Bike have five and fifteen exact test matches respectively after feature projection. Repetition alone does not establish entity leakage. Bank must exclude duration. Bike must exclude casual and registered counts.
- Fraud has 492 positives. Respect timestamp ties and report test prevalence. Housing uses the Géron CSV in dollars. Never compare directly with a differently scaled target.
- Use the corrected Criteo uplift v2.1 archive. The provider reports leakage in the older version. Never use exposure as a pre-treatment covariate.
- Olist and RetailRocket require point-in-time joins. Do not train with item properties updated after the prediction time. Protect test set privacy and keep raw logs local.
- Official Kaggle test labels may be hidden. If an official evaluation cannot be obtained, report only the local split and method.

## Broader suites

[TabArena](https://github.com/autogluon/tabarena) · [OpenML](https://www.openml.org/) · [ANN-Benchmarks](https://ann-benchmarks.com/) · [ADBench](https://github.com/Minqi824/ADBench) · [BEIR](https://github.com/beir-cellar/beir) · [MTEB](https://github.com/embeddings-benchmark/mteb) · [WILDS](https://wilds.stanford.edu/) · [RelBench](https://github.com/stanford-star/relbench) · [MLPerf](https://mlcommons.org/benchmarks/) · [UCR](https://www.timeseriesclassification.com/) · [OGB](https://ogb.stanford.edu/) · [Kaggle CLI](https://github.com/Kaggle/kaggle-cli)

Use the primary provider for canonical data. Secondary links include papers, alternative hosts, APIs, implementations and competition discussions. A mirror may use a different split or licence. Verify before substituting it. No external score in this document is a run of a Rust library.
