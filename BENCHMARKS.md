# Benchmark protocol

## Source inventories

Use `make inventory ID=imdb` to inspect the original archive after download. The Rust reader checks the pinned bytes, visits the members without extracting them to disk and counts the records by partition and class. Compare the resulting `out/imdb/inventory.json` with the [frozen inventories](docs/source-inventories.json) using `make check-inventory ID=imdb`. Counts and hashes must match exactly.

**What counts as the same input?** We hash the complete raw document bytes for 20 Newsgroups and IMDb, the 3,072 channel bytes for CIFAR-10 and the 64 decoded pixel values for Digits. Labels, file names and paths are excluded. The inventory counts every copy after the first across all partitions. A cross-split match counts each test record whose input occurs at least once in training. Different spellings, crops, quotes and formatting changes can evade this check. The P1 split audit below answers a different question about complete projected rows, including the target.

### IMDb · texts and films

The Stanford v1.0 archive holds 100,000 reviews including unlabelled data. We found 98,469 distinct texts. None of the identical labelled inputs had conflicting polarities. A separate comparison of the decompressed byte strings reproduced the digest counts.

| Partition | Reviews | Distinct texts | Bytes of review text |
|---|---:|---:|---:|
| Labelled train | 25,000 | 24,904 | 33,132,823 |
| Official test | 25,000 | 24,801 | 32,350,685 |
| Unlabelled | 50,000 | 49,507 | 66,506,794 |

- **Text overlap:** 123 test reviews (0.492%) appear in labelled training, and 269 (1.076%) in the unlabelled pool. None match both. To measure sensitivity, keep predictions fixed and report accuracy on all 25,000 test reviews, then on the 24,877 without a training match. If unlabelled data was used, the subset excluding both sources contains 24,608 reviews.
- **Film overlap:** the release README and [Maas et al.](https://aclanthology.org/P11-1015/) describe disjoint films. The supplied `urls_pos.txt` and `urls_neg.txt` lists identify 3,456 training films and 3,581 test films. One film ID appears in both (two training reviews and 23 test reviews). Intersecting the unmodified URL strings gave the same result. This is a metadata discrepancy; the URLs identify film pages and cannot establish that two reviews are identical.

Keep the official files intact and report sensitivity results as separate analyses. Do not add the film and text overlap counts: they measure different things. No source text, individual URLs, review IDs or per-input hashes appear in the published inventory.

### Newsgroups cleaning

All 18,846 documents in the MIT by-date archive are distinct before preprocessing. A second pass over the same 11,314 training and 7,532 test documents shows how the [scikit-learn 1.8.0 cleaning rules](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_twenty_newsgroups.py#L103-L159) change the inputs.

| Measure | Original | Headers, footers and quotes removed |
|---|---:|---:|
| Distinct documents | 18,846 | 18,287 |
| Distinct inputs with multiple topic labels | 0 | 22 |
| Distinct inputs shared by both splits | 0 | 18 |
| Test posts matching training | 0 | 226 |
| Nonblank test posts matching training | 0 | 14 |

The cleaner decodes Latin-1 and applies the three heuristics in order. After cleaning, 300 training posts and 215 test posts are blank. Across both partitions, 380 are empty strings and 135 contain only whitespace. Of the 226 test matches, 212 are blank. Different whitespace sequences remain distinct. Matching an empty document says little about whether a classifier has seen the original message.

**Parity check:** the Rust implementation and a separate run of scikit-learn 1.8.0 produced the same SHA-256 over all cleaned documents. In original TAR order, feed each UTF-8 byte length as an unsigned 64-bit big-endian integer, then the bytes themselves. `make check-inventory ID=news` verifies the digest and counts. The [report](docs/datasets/news/) links the source and the [snapshot](docs/source-inventories.json) includes the aggregate digest.

**Scoring rule:** keep all 7,532 test posts in the primary macro-F1, including those with no remaining words. If reporting a nonblank sensitivity analysis, score the same predictions on the 7,317 nonblank test posts. Use all 20 topic labels in both calculations. The cleaned matches are a property of the preprocessing, not evidence by themselves that any score is inflated.

### Image checks

- **Digits:** the compressed file matches scikit-learn 1.8.0 byte for byte. Its 264,712 decompressed bytes are identical to `optdigits.tes` in the [UCI archive](https://archive.ics.uci.edu/dataset/80/optical+recognition+of+handwritten+digits) (SHA-256 `6ebb3d2fee246a4e99363262ddf8a00a3c41bee6014c373ed9d9216ba7f651b8`). All 1,797 images are distinct. The clustering track uses the whole set, with labels reserved for scoring.
- **CIFAR-10:** all 60,000 images have distinct pixel arrays. A separate comparison of the decompressed arrays confirmed the digest counts and RGB channel sums. The binary edition uses one label byte per image and three row-major planes. The inventory checks the label dictionary and batch dimensions. Pixel sums over the full archive are descriptive; normalise models using training statistics only. [Barz and Denzler](https://arxiv.org/abs/1902.00423) show why exact matches alone cannot establish visual independence.

## Digits clustering

`make download ID=digits` followed by `make reproduce ID=digits` runs both initialisations on all 1,797 images. Column 65 is reserved for scoring. Standardise each pixel using its population mean and SD; the three constant columns become zero. Fit ten clusters with Lloyd updates (300 iterations maximum, squared centre movement threshold `1e-4 × 61/64`). Each seed from 0 to 29 starts one NumPy-compatible RandomState stream per method. Draw ten different images uniformly or use greedy k-means++ with four candidates per new centre. Keep the first minimum-inertia fit among four consecutive restarts, then compute adjusted Rand index (ARI) against the labels.

The [paired results](docs/datasets/digits/) describe sensitivity to initialisation on this one sample. They do not measure prediction on new writers. K-means++ averaged 0.517545 ARI and random initialisation 0.513054. The paired difference had population SD 0.053101. The lower-inertia method agreed less with the labels in 20 of 30 pairs.

For the [independent check](docs/digits-crosscheck.json), use scikit-learn 1.8.0 and NumPy 2.3.5 with one thread. Apply `StandardScaler` to the first 64 columns. Fit `KMeans(n_clusters=10, init=method, n_init=1, random_state=rng, algorithm="lloyd", max_iter=300, tol=1e-4)` four times with the same `RandomState(seed)` instance. Compute `adjusted_rand_score` separately. Renumber each partition in order of first occurrence, starting at zero, and hash the 1,797 single-byte IDs in file order. The reference stores SHA-256 of the four concatenated binary digests per seed. All 240 partitions, iteration counts and ARIs matched. Maximum absolute inertia difference was 4.37 × 10⁻¹¹. `make check-site` requires exact digests, iteration counts and winning indices, ARI within 10⁻¹² and inertia within 10⁻⁷.

## Rust baselines

The [frozen Rust runs](docs/rust-results.json) cover four of the [twelve prepared datasets](docs/profiles.json). We ran 12 deterministic baselines on an Apple M5 Pro, macOS 26.4.1 arm64, with Rust 1.100.1 in release mode and [locked dependencies](Cargo.lock). All aggregate outputs matched on a repeat run. These single-split experiments measure predictive quality; they do not estimate training speed or uncertainty across new samples.

```sh
make download ID=movies
make download ID=har
make download ID=news
make download ID=imdb
make download ID=digits
make reproduce ID=all
```

`make reproduce` rebuilds each data split and refits the models. It checks revision, row counts, ordered CSV and source-ID SHA-256 hashes, group hashes where present, model identities, confusion matrices and all reported metrics. Integer counts must match exactly; the absolute tolerance for floating-point results is 10⁻¹². The platform and package version are recorded separately. To inspect a new run without enforcing the snapshot, use `make benchmark ID=all`.

### MovieLens 100K · predicting ratings

Use the 80,000 ratings in `u1.base` to predict the 20,000 in `u1.test`. The global baseline predicts 3.52835 for every rating. The second model uses the training mean for each of 1,650 observed films, falling back to 3.52835 for 32 test ratings of unseen films. Neither model uses user identity. Errors are in rating points on the 1–5 scale.

| Model | RMSE ↓ | MAE ↓ |
|---|---:|---:|
| Global mean | 1.153676 | 0.968049 |
| Item mean | 1.033411 | 0.827568 |

The item mean reduced RMSE by 10.42% versus the constant prediction. Both CSV hashes matched the Mac Python exports. Rust RMSE was 1.0334113714152866; both Python runs returned 1.0334113714152895. This checks the item-mean calculation. Ranking, personalisation and generalisation to new users need other experiments.

### UCI HAR v1.0 · predicting activities for unseen participants

The [HAR report](docs/datasets/har/) uses the 561 supplied features per window. UCI assigns 21 people to training (7,352 windows) and nine to test (2,947 windows). The loader checks both subject files, rejects any shared participant and excludes the IDs from the predictors. This matters because adjacent 2.56-second windows overlap by 50%.

| Model | Macro-F1 ↑ | Accuracy ↑ | Mean participant F1 ↑ | Participant F1 range |
|---|---:|---:|---:|---:|
| Training majority | 0.051378 | 0.182219 | 0.051269 | 0.046–0.055 |
| Nearest centroid | 0.836953 | 0.845266 | 0.827497 | 0.735–0.911 |
| Standardised nearest centroid | 0.813256 | 0.822531 | 0.804150 | 0.694–0.916 |
| Standardised ridge, α = 1 | 0.962370 | 0.961656 | 0.959599 | 0.875–1.000 |

**Fitting.** Predict the most frequent training class, or choose the nearest training class mean by squared Euclidean distance. The two centroid variants use the same rows and differ only in scaling. Standardised models subtract each training column mean and divide by its population standard deviation (one for constant columns). Ridge uses centred one-hot labels and solves `(XᵀX + I)W = XᵀY` by Cholesky factorisation in `f64`. Add training class proportions as unpenalised intercepts. Choose the largest score, breaking ties by the smallest class ID. There was no hyperparameter search.

**Scoring.** For each class, F1 is twice the true positives divided by actual plus predicted support; a zero denominator gives zero. The primary score is the mean of the six F1 values from a single pooled confusion matrix. Individuals contributed 288–381 windows each. For a second view, compute macro-F1 separately for each person and average the nine scores equally. All nine contributed every activity. The range describes these participants, not a confidence interval.

**Error analysis.** Standardising reduced centroid macro-F1 by 0.023697. Ridge correctly classified 2,834 windows, with 79 of the 113 mistakes between sitting and standing. The [source paper, Table 4](https://www.esann.org/sites/default/files/proceedings/legacy/es2013-84.pdf) reports 96% accuracy for a one-vs-all Gaussian SVM tuned by ten-fold cross-validation. We transcribed the matrix and checked all six class totals against the official test set. The same Rust scoring function gives 2,840 correct, accuracy 0.963692 and macro-F1 0.963850. The latter is **derived here**, not a score quoted by the authors. Different tuning budgets and no paired predictions preclude a significance claim. The [statistics JSON](docs/datasets/har/stats.json) contains both the published matrix and local measurements.

### Text classification

Two comparisons answer different questions. **Changing the input** requires fitting a new vocabulary and classifier on the same training IDs. **Changing the evaluation set** keeps the fitted model and its test predictions fixed. Primary scores always cover the entire official test set.

| Dataset and metric | Model | Official test | Sensitivity subset |
|---|---|---:|---:|
| [Newsgroups](docs/datasets/news/) · macro-F1 | Training majority | 0.005031 | 0.005060 |
| 7,532 posts → 7,317 nonblank | Multinomial NB | 0.589002 | 0.606572 |
| | TF-IDF + linear SVM | 0.688108 | 0.703696 |
| [IMDb](docs/datasets/imdb/) · accuracy | Training majority | 0.500000 | 0.498653 |
| 25,000 reviews → 24,877 unmatched | Multinomial NB | 0.813840 | 0.813523 |
| | TF-IDF + logistic regression | 0.888560 | 0.888532 |

**Newsgroups.** The cleaned SVM got 5,241 posts right. Its 39,423-term training vocabulary left 314 training and 224 test vectors empty. Of the latter, 215 posts were blank after cleaning and nine contained text but no retained term. With no intercept, a zero vector gives equal scores for all topics. The smallest label (`alt.atheism`) was correct on eight of the 215 blank posts. Scoring the 7,317 nonblank posts, including the nine with empty vectors, raises macro-F1 by 0.015588.

**Restoring headers, signatures and quotes** increased the training vocabulary to 56,431 terms. The refitted SVM got 6,464 of the same 7,532 posts right, with macro-F1 **0.851664**. Only the unfiltered model was correct on 1,417 posts; only the cleaned model was correct on 194. Even on the same 7,317 posts that were nonblank after cleaning, the scores were 0.852045 unfiltered versus 0.703696 cleaned. Removing blank posts from scoring therefore explains little of the gap. The comparison changes all three cleaning rules together; it cannot assign the difference to any one field.

**IMDb.** Logistic regression got 22,214 reviews right, including 110 of the 123 [exact matches](#imdb--texts-and-films) in labelled training. Accuracy went from 88.856% to 88.85316% when we scored only the 24,877 unmatched reviews. This 0.00284 percentage point difference describes a change of test population. It does not estimate the effect of deleting duplicates and retraining. Neither the 50,000 unlabelled reviews nor the film URLs were used for fitting or selection.

#### Fitting rules

1. Read the labelled TAR members in archive order within each partition. Assign source ordinals to training first, then test, and class IDs starting at 1 in alphabetical training-label order. Use [cleaned Newsgroups posts](#newsgroups-cleaning) or the original UTF-8 IMDb reviews including markup. Keep paths and ratings out of the inputs.
2. Lowercase ASCII letters and extract maximal `[a-z0-9_]{2,}` runs. Keep tokens present in at least two distinct **training** documents. There are 44,770 IMDb terms. The majority rule uses training counts. Multinomial naive Bayes uses raw term counts, empirical class priors and additive smoothing α = 1.
3. For each nonzero count `c`, use `(1 + ln c) × (1 + ln((N + 1)/(df + 1)))` with training document count `N` and training document frequency `df`. L2-normalise each nonempty vector. Leave empty vectors at zero.
4. Fit one squared-hinge linear SVM per topic versus the rest, or a binary logistic regression for positive sentiment. Both minimise `½‖w‖² + C Σ loss` with `C = 1`, no intercept or class weights. Rust uses dual coordinate descent from zero, reshuffling rows with MT19937 seed 42 per binary problem. Stop after a pass with maximum absolute coefficient change ≤ 10⁻⁸, or fail after 1,000 passes. Independent topic fits may run in parallel.
5. Break ties by smallest class ID. Compute macro-F1 over the complete class list, including all 20 topics on both Newsgroups populations. Confusion matrices use true labels for rows and predictions for columns.

#### Independent prediction checks

We separately read both original archives, applied scikit-learn 1.8.0's Newsgroups cleaner and compared all **68,846** labelled texts, targets and source ordinals to the Rust exports. Training-only `CountVectorizer` and `TfidfTransformer(sublinear_tf=True)` used the token and weighting rules above. For the linear models we used `LinearSVC(dual=True, tol=1e-7, max_iter=5000)` and `LogisticRegression(solver="liblinear", tol=1e-11, max_iter=2000)`, both with `fit_intercept=False`, `C=1` and `random_state=42`. The count model used `MultinomialNB(alpha=1)`.

All **105,128** predictions matched: four sets of 7,532 including the unfiltered SVM, and three sets of 25,000. Full and subset confusion matrices matched for all seven runs. The [independent snapshot](docs/text-crosscheck.json) records SHA-256 over one unsigned byte per one-based predicted class in test order. It also fingerprints each retained set of source ordinals (decimal ID followed by LF) and the pair of confusion matrices (compact JSON). `make check-site` checks these against the frozen Rust results offline. `make reproduce ID=news` and `make reproduce ID=imdb` refit the Rust models and check the same evidence.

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

For a clean comparison, generate Python exports and model results together. Check the input and output hashes before interpreting a score difference. `make parity` writes `out/ID/parity.json`, while `make profile ID=p1` writes `profile.json` without the Python comparison.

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
