![Bench Atlas, mountains and a rising sun](docs/hero.png)

# Bench Atlas · Machine learning datasets & reproducible benchmarks

[![Tests](https://github.com/dmoliveira/bench-atlas/actions/workflows/test.yml/badge.svg)](https://github.com/dmoliveira/bench-atlas/actions/workflows/test.yml)
[![Catalogue](https://img.shields.io/badge/datasets-50-0b696b)](DATASETS.md)
[![Rust](https://img.shields.io/badge/Rust_SDK-41_public_pins-a84912)](examples/download.rs)
[![Splits](https://img.shields.io/badge/native_splits-12-0b696b)](docs/profiles.json)
[![Baselines](https://img.shields.io/badge/Rust_baselines-14-a84912)](docs/rust-results.json)
[![Results](https://img.shields.io/badge/reference_runs-9-174361)](BENCHMARKS.md)
[![Integrity](https://img.shields.io/badge/integrity-SHA--256-684881)](sources.json)

Find a research dataset, check which split a published score used, and reproduce a baseline in your own stack. Bench Atlas brings **50 workloads** in classification, regression, forecasting, recommendations, vision, retrieval, graphs and other areas into a single field guide.

**[Explore the atlas ↗](https://dmoliveira.github.io/bench-atlas/)** · [Illustrated field map](https://dmoliveira.github.io/bench-atlas/field-map.svg) · [Quickstart](START_HERE.md) · [Datasets](DATASETS.md) · [Download guide](DOWNLOADS.md) · [Comparison rules](BENCHMARKS.md) · [Manifest](docs/manifest.json)

**[Read the paper](https://dmoliveira.github.io/bench-atlas/paper/)** · [PDF](https://github.com/dmoliveira/bench-atlas/releases/download/paper-v0.3.0/bench-atlas-paper-v0.3.0.pdf) · [LaTeX and reproduction guide](paper/) · [Draft 0.3.0 release](https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.3.0). How can two runs agree on every MovieLens test rating yet disagree on which films are new? The paper traces that discrepancy to TabRivet’s validation split and examines a solver change in Scikit-learn in Rust that improved numerical accuracy while raising test error.

Choose a subject on the illustrated map to filter the catalogue. The same symbol follows each dataset from the [printable chart](docs/field-map.svg) to its report.

<details>
<summary>🏝️ Browse the six islands</summary>

[![Map of the six subject islands](docs/islands-804.webp)](https://dmoliveira.github.io/bench-atlas/)

[Science & health](https://dmoliveira.github.io/bench-atlas/#island-science) · [Finance & society](https://dmoliveira.github.io/bench-atlas/#island-money) · [Places & energy](https://dmoliveira.github.io/bench-atlas/#island-places) · [Commerce & media](https://dmoliveira.github.io/bench-atlas/#island-commerce) · [Text & search](https://dmoliveira.github.io/bench-atlas/#island-language) · [Vision & audio](https://dmoliveira.github.io/bench-atlas/#island-vision)

</details>

**[Evidence audit](AUDIT.md)** · Check what has been downloaded, prepared and benchmarked, and what is still pending for v1. Run `make audit GROUP=bike` after downloading Bike Sharing to verify its local data against the published report.

Each [dataset folder](docs/datasets/) has a report, machine-readable metadata and statistics. Start with [Bike Sharing](docs/datasets/bike/) for hourly forecasting, [MovieLens](docs/datasets/movies/) for recommendation, [MolHIV](docs/datasets/mol/) for graph learning or [SciFact](docs/datasets/beir/) for scientific retrieval.

## 🧭 Download your first dataset

With stable Rust, Git and Make, start with the 280 KB Bike Sharing archive from UCI:

```sh
git clone https://github.com/dmoliveira/bench-atlas.git
cd bench-atlas
make plan ID=bike
make download ID=bike
make verify ID=bike
make prepare ID=bike
make read-split
```

`make help` lists the commands. `make install` puts `atlas` on your Cargo path. Try `atlas list native`, `atlas inspect bank` or `atlas download p1 --dry-run`. The Rust downloader checks lengths and SHA-256, resumes interrupted transfers and keeps upstream files in `data/raw/<id>/<revision>/`.

### Download in rank order

```sh
make access                  # Local requirements and sizes, all 50 entries
make check-access            # Test the eight Kaggle competition permissions
make check-access GROUP=all  # Probe all download endpoints without saving data
make download-all            # Serial, 128 MiB per dataset by default
make verify ID=all           # Offline verification, including local receipts
```

All 50 workloads have a Rust acquisition path. See [`.env.example`](.env.example) for the two settings. Eight [Kaggle competitions](START_HERE.md#kaggle-competitions) share `KAGGLE_API_TOKEN`. For [Microsoft WEB10K](START_HERE.md#microsoft-research), use the original licensed ZIP or set `MSLR_WEB10K_URL` locally.

A batch continues after an unavailable entry and reports failure if anything is missing. Review sizes with `make access` before raising `MAX_MIB` for a large transfer. To use another disk, pass the same `DATA_DIR=/path/to/cache` to each Rust command.

### Try a large dataset on a small disk

```sh
make plan-sample ID=all     # Inspect six development samples
make sample ID=higgs        # Read 256 KiB of the 2.82 GB archive
make verify-sample ID=higgs # Check 1,000 complete CSV records offline
```

[Other small downloads](DOWNLOADS.md#small-downloads) include RelBench churn tables, Camelyon17 patch metadata, Speech Commands test audio, one MVTec bottle and mask, and COCO validation annotations. Each sample has its own checksums and directory.

### After preparing Bike Sharing

**Ready to train:** `data/prepared/bike/hour-2011-2012/` contains `train.csv`, `test.csv`, their row ID files and `schema.json`. The `target` is hourly hires. Training stops on 7 August 2012 at 11:00; testing begins at noon. See [the Rust split reader](examples/read_split.rs).

## 🔍 Check a dataset for overlap

```sh
make download ID=imdb
make inventory ID=imdb
make reproduce ID=imdb
```

In [IMDb Reviews](docs/datasets/imdb/), 123 of the 25,000 test texts also occur in labelled training. A further 269 occur in the unlabelled pool. The [source inventories](docs/source-inventories.json) compare raw inputs without using the labels. They also cover [20 Newsgroups](docs/datasets/news/), [CIFAR-10](docs/datasets/cifar/) and [Digits](docs/datasets/digits/). See the [audit and sensitivity protocol](BENCHMARKS.md#source-inventories).

## 🔬 Reproduce a full experiment in Rust

```sh
make download ID=movies
make reproduce ID=movies
make download ID=har
make reproduce ID=har
make download ID=news
make reproduce ID=news
```

Each experiment rebuilds the official split from the local cache, trains fixed baselines and checks the results against [published scores and split hashes](docs/rust-results.json).

| Dataset | Held-out comparison | Finding |
|---|---|---|
| [MovieLens 100K](docs/datasets/movies/) | Global mean → item mean | RMSE fell from 1.153676 to 1.033411 on the same 20,000 ratings. |
| [Human Activity Recognition](docs/datasets/har/) | Nearest centroid → standardised ridge | Macro-F1 rose from 0.836953 to 0.962370 on nine unseen participants. Sitting and standing accounted for 79 of 113 ridge errors. |
| [20 Newsgroups](docs/datasets/news/) | Cleaned → unfiltered posts | The linear SVM scored 0.688108 macro-F1 on cleaned text and 0.851664 with headers, signatures and quotes retained, on the same 7,532 posts. |
| [IMDb Reviews](docs/datasets/imdb/) | Full test → no training matches | Logistic regression scored 88.856% accuracy on 25,000 reviews and 88.853% on the 24,877 without a labelled training match. |

For [Digits](docs/datasets/digits/), `make download ID=digits` and `make reproduce ID=digits` compare two K-means initialisations across 30 seeds. The method with lower inertia scored worse against digit labels on 20 seeds.

With all five datasets cached, `make reproduce ID=all` checks 14 baselines. `make benchmark ID=all` runs them without enforcing score agreement. The [text experiments](BENCHMARKS.md#text-classification) include an independent check against scikit-learn: all 105,128 predictions matched, including the unfiltered comparison.

## 🦀 Rust SDK

```sh
cargo add bench-atlas --git https://github.com/dmoliveira/bench-atlas.git
```

```rust
use bench_atlas::Cache;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cache = Cache::new("data")?;
    let plan = cache.plan("bike")?;
    println!("{} bytes · {}", plan.bytes, plan.source.terms);
    for file in cache.download("bike")?.files {
        println!("{}  {}", file.sha256, file.path.display());
    }
    let data = cache.prepare("bike")?;
    println!("{} held-out rows", data.profile().test.target.rows);
    data.save(cache.prepared_path("bike")?)?;
    Ok(())
}
```

The 41 public workloads pin 59 files (53,039,985,766 bytes). Of these, 35 workloads have full local hash checks. Six large releases have provider or registry checksums and live endpoint checks. The Amazon Reviews and Criteo Click Logs downloads are named subsets. [SDK example](examples/download.rs) · [Sizes, credentials and offline use](START_HERE.md)

The nine public Python reference datasets also support **offline Rust preparation**, from nested ZIP archives and spreadsheets to raw IDX images. The [split audit](BENCHMARKS.md#native-split-audit) compares 97,130,394 ordered cells against the Mac reference exports. Run `make profile ID=p1` for statistics without writing the split files.

## 📊 Reference results

These Linux reference runs cover 1,120,648 observations across nine workloads. A [Mac rerun](BENCHMARKS.md) matched all dimensions and five scores exactly. Scores are task-specific; a local holdout and a competition leaderboard measure different things.

Dataset ID | Train | Test | Features | Reference | Score
---|---:|---:|---:|---|---:
cancer | 455 | 114 | 30 | Extra Trees | ROC-AUC 0.9970
housing | 16,512 | 4,128 | 9 | Extra Trees | RMSE 54,986.0454
concrete | 824 | 206 | 8 | Extra Trees | RMSE 5.4646
bank | 36,168 | 9,043 | 15 | Extra Trees | AP 0.4255
fraud | 227,845 | 56,962 | 30 | Extra Trees | AP 0.7951
cover | 464,809 | 116,203 | 54 | Extra Trees | Accuracy 0.7594
fashion | 60,000 | 10,000 | 784 | Extra Trees | Accuracy 0.8602
movies | 80,000 | 20,000 | 2 | Item mean | RMSE 1.0334
bike | 13,903 | 3,476 | 7 | Extra Trees | MAE 71.6756
ames | 1,168 | 292 | 79 | Local Kaggle file required | Pending

## 🏃 Run the suite

The optional reference models use the handover's pinned Python 3.12 environment. To reproduce one or all nine:

```sh
make setup-reference
make reference ID=cancer
make compare GROUP=cancer
make reference ID=public
make parity ID=p1
make compare GROUP=p1
```

Train on `out/cancer/train.csv` with `target` as the response. Evaluate once on `out/cancer/test.csv` using the probability of malignancy. CSVs can be used from Rust, Python or another runtime.

> [!IMPORTANT]
> With [House Prices access](START_HERE.md#kaggle-competitions), run `make download ID=ames`, `make ames-train` and `make reference ID=ames`. The Rust export checks both partitions and copies only the labelled `train.csv` into `data/ames/`. The local log RMSE uses a holdout from this file. It cannot be compared directly with the private leaderboard.

The other loaders use scikit-learn's bundled data or download on demand. The first network run requires access to UCI, GroupLens, Kaggle and GitHub. Downloads are checked against [SHA-256 hashes](checksums.json). If a provider changes an archive, verify its version before updating a hash. If Kaggle requires sign-in for fraud data, place the original unmodified dataset ZIP at `data/fraud.zip`. The checksum must match. Raw data, splits and local results stay out of Git. Each provider retains its own terms, including GroupLens usage restrictions. Review the [source links](DATASETS.md) before use or redistribution.

## 🔬 Reproduce a comparison

- Use seed 42 and the exported split. Random partitions use a 20% holdout. Bank, cancer and cover use stratification. Bike and fraud use a chronological holdout. MovieLens uses u1 and Fashion-MNIST uses the official split.
- The reference uses 32 Extra Trees, maximum depth 16 and one worker. Categories follow training order with unseen values encoded as -1. Numerical imputation uses training medians. MovieLens uses the training item mean with a global fallback.
- AP means average precision. Housing predicts dollars in the Géron edition. Its features and units differ from scikit-learn's California loader. Bike uses calendar information only. The local Ames target uses natural logs for modelling and scoring.
- Use validation folds within training for tuning. Record the hardware, versions, threads and tuning budget. Report training, inference and peak memory separately. The JSON seconds field covers preprocessing through scoring in a single run, excluding loading and CSV export. It is unsuitable for a speed ranking.
- For reference implementations see [Surprise](https://surpriselib.com/), [Fashion-MNIST](https://github.com/zalandoresearch/fashion-mnist#benchmark) and [scikit-learn forecasting](https://scikit-learn.org/stable/auto_examples/applications/plot_time_series_lagged_features.html). Match splits and features before comparing scores.

## 🗺️ Roadmap

- **Data access.** Validate Ames with authorised competition data. Extend coverage to [Home Credit](https://www.kaggle.com/competitions/home-credit-default-risk/discussion/64821), Rossmann and MSLR with leak checks and fixed evaluation folds.
- **Larger studies.** Start with HIGGS, [M5 winning code](https://github.com/Mcompetitions/M5-methods) and [OTTO](https://github.com/otto-de/recsys-dataset). Record memory requirements and provide small development subsets where permitted.
- **New tasks.** Add sparse multi-label, survival, online learning, causal effects, approximate search, audio, detection, event streams, graphs and retrieval.

See the [implementation queue and 15 synthetic study plans](PRIORITIES.md) for execution order. For a new benchmark, include provenance, access terms, schema checks, split logic and a measured baseline.

## 🛠 Contribute

Run `make check` for Rust tests, formatting and linting. `make test-reference` checks the Python reference after setup. Public CI uses fixtures and bundled data. Run `make preview` to serve the site at `http://127.0.0.1:8000`.

Edit [workloads](catalogue.psv), [research notes](research.psv), [download recipes](downloads.json), [reviewed native sources](sources.json), [map artwork and membership](assets/bench-atlas/) and [synthetic specifications](synthetic.psv). The Rust generator reads those files and the frozen result snapshots. `make site` rebuilds the public reports, printable map, Markdown guides, [manifest](docs/manifest.json) and [sitemap](docs/sitemap.xml). `make check-site` detects stale output.

[Report a source change](https://github.com/dmoliveira/bench-atlas/issues) · [Release notes](CHANGELOG.md) · [Offline explorer](docs/index.html)
