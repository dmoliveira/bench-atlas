# Benchmark protocol

## Native split audit

The Rust SDK prepared all nine public P1 workloads directly from verified provider files. The [aggregate profiles](docs/p1-profiles.json) compare those rows with the [Apple Silicon Python exports](docs/reproduction-macos-arm64.json). Both checks cover **1,120,648 rows**. The original Linux run lacks split fingerprints and is outside this cell-level comparison.

| Workload | Cells checked | Repeated rows | Test rows matching training | Python CSV bytes identical¹ |
|---|---:|---:|---:|---|
| cancer | 17,639 | 0 | 0 | No |
| housing | 206,400 | 0 | 0 | Yes |
| concrete | 9,270 | 25 | 6 | No |
| bank | 723,376 | 16 | 5 | Yes |
| cover | 31,955,660 | 0 | 0 | Yes |
| fraud | 8,829,017 | 1,081 | 0 | No |
| fashion | 54,950,000 | 0 | 0 | Yes |
| movies | 300,000 | 0 | 0 | Yes |
| bike | 139,032 | 541 | 15 | Yes |
| **Total** | **97,130,394** | **1,663** | **26** | **6 of 9 pairs** |

¹ Both CSV SHA-256 digests matched. The other pairs differ in numeric text formatting or rounding. Headers, dimensions, integer and categorical fields, and missing positions must match exactly. The per-cell float rule is `abs(rust − python) ≤ 1e−12 × (1 + abs(python))`. Cancer and Concrete matched after parsing; Fraud had 127,152 nonzero floating-point differences with maximum absolute error 9.91 × 10⁻¹⁷. All 18 Python export hashes matched the recorded Mac run.

**No source ordinal crossed partitions.** Repeat counts are additional copies of complete projected CSV rows, including the target. A test match counts each test observation with at least one identical projected training row. These checks do not rule out entity leakage. For instance, unrelated Bike observations can share every calendar feature and count. For Concrete, a formulation-grouped split would instead test generalisation to unseen mixtures.

Rust reproduces the seed-42 NumPy `RandomState` permutation for random partitions. Stratification allocates training counts using sklearn's fractional-remainder rule, shuffles within ordered classes and shuffles each partition. Time splits use stable ordering and move boundary ties into test. MovieLens and Fashion-MNIST retain the official files. Every profile records ordered split hashes and, where applicable, the actual time window.

```sh
make download ID=p1
make prepare ID=p1
make setup-reference
make reference ID=public
make parity ID=p1
```

For a clean comparison, generate Python exports and model results together. Check the input and output hashes before interpreting a score difference. `make profile ID=p1` computes profiles without Python and omits the optional reference check.

## 🔁 Reproduction log · P1 · 17 December 2026

The [Linux x86_64 snapshot](docs/results.json) came with the project. We reran its Python reference estimators on an Apple M5 Pro (arm64, 64 GiB, macOS 26.4.1) after checking the source files with the Rust SDK. Both runs used Python 3.12.16 and scikit-learn 1.8.0. The Mac environment also used NumPy 2.3.5, pandas 2.2.3, SciPy 1.18.1 and xlrd 2.0.1. The cancer reference uses scikit-learn's bundled copy; the Rust download is the UCI archive.

| Dataset | Metric | Linux | macOS | Mac − Linux |
|---|---|---:|---:|---:|
| cancer | ROC-AUC ↑ | 0.9970238 | 0.9970238 | 0 |
| housing | RMSE ↓ | 54,986.0453867 | 54,986.0453867 | 0 |
| concrete | RMSE ↓ | 5.4645624 | 5.4240422 | −0.0405202 |
| bank | AP ↑ | 0.4254851 | 0.4268775 | +0.0013924 |
| cover | Accuracy ↑ | 0.7594124 | 0.7590596 | −0.0003528 |
| fraud | AP ↑ | 0.7951049 | 0.7951049 | 0 |
| fashion | Accuracy ↑ | 0.8602000 | 0.8606000 | +0.0004000 |
| movies | RMSE ↓ | 1.0334114 | 1.0334114 | 0 |
| bike | MAE ↓ | 71.6756323 | 71.6756323 | 0 |

**Five of nine scores matched exactly.** Model names, metrics, training and test counts, feature counts and missing-cell counts matched for all nine. The Linux archive contains no split fingerprints, so we cannot establish row-for-row identity or attribute the four differences to hardware. A single run per environment gives no estimate of variance. The [paired results](docs/reproduction-macos-arm64.json) include SHA-256 digests of both Mac CSV exports for future comparisons. They identify the serialized bytes, including formatting and row order.

```sh
make setup-reference
make download ID=p1
make reference ID=public
make compare GROUP=p1
target/release/atlas compare p1 --json
```

`compare` checks the run identity and dimensions above and reports signed differences. Add `--exact` to fail on any score difference. Generate fresh exports with `--export` before recording fingerprints. The original scores stay fixed. Timings include preprocessing and scoring; they cannot establish a speedup.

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
