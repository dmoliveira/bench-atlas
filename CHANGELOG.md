# v0.4.0-dev · Native preparation and Rust experiments

- Nine offline Rust loaders and split readers. Export CSVs, ordered source positions, schema and aggregate train/test statistics.
- Verified all 97,130,394 cells against the Python outputs within the documented tolerance. [Methods and results](BENCHMARKS.md#native-split-audit).
- Added UCI HAR as the tenth preparation. Check disjoint participants, retain all 561 features and report per-participant variation.
- Run and reproduce six [Rust baselines](BENCHMARKS.md#rust-baselines) on MovieLens 100K and HAR. The guide includes a searchable benchmark filter, per-class diagnostics and a comparison with the original HAR paper.
- Save checked CSV comparisons to `out/ID/parity.json` so ordinary profiling preserves the evidence.
- Added Rust downloads and [streaming source inventories](BENCHMARKS.md#source-inventories) for 20 Newsgroups, IMDb Reviews, CIFAR-10 binary and Digits. Counts cover the original partitions before preprocessing.
- Measured exact review and film overlap in IMDb. The official 25,000-review test set has 123 matches in labelled training and 269 others in the unlabelled pool.
- Verified the Rust Newsgroups cleaner against all 18,846 scikit-learn outputs. Of 226 test-to-training matches after cleaning, 212 were blank. Use `make check-inventory ID=news` to reproduce the comparison.
- Prepared 68,846 labelled documents with multiline CSV support, training label dictionaries and explicit empty strings. Newsgroups and IMDb bring the total to 12 native preparations.
- Measured six [text baselines](BENCHMARKS.md#text-classification) and a separate unfiltered Newsgroups comparison. All 105,128 predictions matched the independent scikit-learn check. Reproduction checks include the precise test subsets used for sensitivity scores.
- Added a [requirements audit](AUDIT.md), `make audit` for offline verification and `Prepared::verify_saved` for checking existing exports without writing them.
- Added [Digits clustering](BENCHMARKS.md#digits-clustering) with two initialisations, 30 paired seeds and 240 partitions checked against scikit-learn.
- Browse 50 illustrated reports on [six subject islands](https://dmoliveira.github.io/bench-atlas/) and a [printable field map](https://dmoliveira.github.io/bench-atlas/field-map.svg). Prepared reports show the measured train/test split.
- Added ranked access checks, authenticated Rust downloads for eight Kaggle competitions and licensed OneDrive or ZIP import for Microsoft WEB10K. [Account setup](START_HERE.md#kaggle-competitions) · [Environment template](.env.example).
- Pinned 59 files across all 41 public workloads. Verified 43 complete files on disk for 35 workloads. The six remaining public releases have published checksums and live probes. Filter the catalogue by verification status.
- `make access` estimates missing bytes on the selected cache volume. `make download-all` tries every rank in order and reports incomplete batches. `make verify ID=all` checks all 50 offline.
- Check Kaggle archive contents, including individually zipped tables. `make ames-train` validates House Prices partitions and exports the authorised labelled table for the handover reference.
- Added bounded, independently checked [development samples](DOWNLOADS.md#small-downloads) for all six multi-GB public workloads. `make sample ID=higgs` retrieves 1,000 complete rows.

# v0.3.0 · Verified dataset acquisition

17 December 2026

- Rust SDK and `atlas` CLI: discover 50 workloads, preview downloads, fetch pinned artifacts, resume and verify offline.
- Validated 23 upstream files for 20 datasets (596,016,758 bytes). Versioned local storage, SHA-256 checks, size limits and P1 cache compatibility.
- Reran nine Python reference experiments on Apple Silicon. [Paired results and limitations](BENCHMARKS.md).
- Grouped Make commands, offline transfer fixtures and Rust CI.
- Research notes and individual folders for all 50 workloads. Rust now generates the searchable site, JSON-LD, sitemap, reports and machine-readable catalogue.

# v0.2.1 · Research handover

17 December 2026

- Expanded the catalogue to 50 sources and 15 synthetic specifications. P1 retains ten loaders and nine measured reference runs.
- Added a machine-readable work queue, related papers, comparison rules and an implementation handover.
- This snapshot prepares the implementation. No P2–P5 models or synthetic workloads have been benchmarked here.

# v0.2.0 · Dataset field guide

17 December 2026

- Download commands, access notes, splits and feature descriptions for all 30 datasets.
- Measured statistics for 14 datasets, including nine P1 reference runs. Verification filters separate measurements, metadata and published counts.
- Duplicate and missing-value counts before imputation. Raw files stay local.
- P2 and P3 have acquisition instructions only. Competition downloads require local access.

# v0.1.0 · First ascent

17 December 2026

- Ten P1 dataset loaders with local caching, repeatable splits and optional CSV export.
- Nine measured baselines covering 1,120,648 observations. The House Prices path has a synthetic fixture test and awaits the original Kaggle file.
- Searchable field guide with source links, split statistics and phase and difficulty filters.
- Twenty planned P2 and P3 tasks covering industry and research benchmarks.
- Offline unit tests and a GitHub Actions check for generated documentation.

Scores come from one Linux x86_64 environment using Python 3.12 and scikit-learn 1.8. No Mac timings or Rust comparisons are claimed.
