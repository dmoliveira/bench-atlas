# 🧭 Bench Atlas quickstart

[Dataset catalogue](DATASETS.md) · [Evaluation rules](BENCHMARKS.md) · [Implementation queue](PRIORITIES.md) · [Rust example](examples/download.rs)

## 1. Find a dataset

Install stable Rust (1.89 or later), Git and Make. Linux builds using native TLS need `pkg-config` and OpenSSL development headers. The catalogue is embedded in the executable. A browser, Python and a network connection are optional for browsing after installation.

```sh
git clone https://github.com/dmoliveira/bench-atlas.git
cd bench-atlas
make help
make install
atlas list
atlas list native
atlas inspect bike
```

Each entry represents a specific task, edition and evaluation protocol. For example, `bike` means **hourly** Capital Bikeshare rentals predicted from seven calendar variables. Weather and member counts are excluded. The largest dataset by row count may be a poor choice if your question needs a different split.

## 2. Plan the transfer, then verify the bytes

```sh
atlas download bike --dry-run
atlas download bike
atlas verify bike
atlas download bike --offline --json
```

| Command | What happens |
|---|---|
| `list p1 --json` | Ranked metadata, links, evaluation guidance and any frozen reference result. |
| `inspect ID` | Full provider record. `native.files` lists the exact URLs, expected byte counts and SHA-256 pins. |
| `access all` | Offline requirements by rank. “On disk” checks presence only. `--probe` checks remote access without saving a dataset. |
| `download ID --dry-run` | Prints the size of the original files, terms URL, revision and local destination. No cache changes. |
| `download ID` | Fetches only reviewed files over HTTPS. Checks available disk space, status, length and digest before promoting a partial file. |
| `verify ID` or `download ID --offline` | Reads and hashes local files. Exits unsuccessfully on a missing or invalid artifact. |
| `inventory ID` | Streams verified source records, measures class counts and exact input matches, and writes `out/ID/inventory.json`. |
| `profile ID` | Verifies and parses the local cache, then writes aggregate statistics to `out/ID/profile.json`. |
| `prepare ID` | Also saves training and test CSVs, source ordinals and a feature schema. |
| `benchmark ID` | Trains and evaluates Rust models offline, writing `out/ID/benchmark.json`. Add `--check-snapshot` to verify the result. |
| `compare ID` | Compares an existing local reference run with its Linux snapshot. [Interpretation](BENCHMARKS.md). |

By default, `bike` lands at `data/raw/bike/hour-2011-2012/bike.zip`. Its `receipt.json` records the provider, URLs, digests, paths, revision and retrieval times. Use `--data-dir /path/to/cache` for a shared cache. The original P1 reference code looks in `data/` at the project root; compatible artifacts are hard-linked there. Keep original files read-only in your own workflows.

### Larger batches

```sh
atlas download p1 --dry-run --jobs 1
atlas access p1
atlas download p1
atlas verify p1
atlas download native --dry-run --json
```

`p1`–`p5` select phases, `native` selects public SHA-256 pins and `kaggle` selects competitions. `make download-all` tries the full catalogue in rank order. A blocked account, missing manual file, size limit or bad digest makes the batch exit unsuccessfully after the other items run. `--json` writes a record per success to stdout; diagnostics go to stderr. Use `make access` first to see the local requirements. `make check-access GROUP=all` opens the remote endpoints in order and inspects a 16-byte prefix per file. A probe checks access, not the full file hash.

The default limit is **128 MiB per dataset**, prior to decompression. A batch can exceed that in total. Check the plan before raising the cap; for example, `atlas download rocket --max-mib 291` requests the 304,719,974-byte original ZIP. Use `--jobs 1` for serial transfers or up to eight workers for separate datasets. Keep space for additional prepared data. The Mac reference CSV exports alone occupied about 386 MiB.

`make access` totals known missing files, counts unknown sizes separately and checks the cache volume, leaving 256 MiB in reserve. A partial file is budgeted at full size in case its server restarts the transfer. Already cached files are rechecked without raising the limit. For a different cache, use e.g. `make access DATA_DIR=/Volumes/Research/bench-data`, then pass that same `DATA_DIR` to the Rust download, verification, preparation and benchmark commands.

### Small downloads

```sh
make plan-sample ID=all
make sample ID=higgs
make verify-sample ID=higgs
```

The six [named samples](DOWNLOADS.md#small-downloads) exercise readers and schemas. Use `ID=all` to fetch them in rank order, or select `higgs`, `rel`, `cam`, `speech`, `mvtec` or `coco`. Together they need 150.33 MB of input and 173.57 MB of output before any further extraction. Check the dataset terms shown by `plan-sample`, including MVTec's non-commercial licence.

Atlas reads a bounded range for HIGGS, Camelyon17, MVTec AD and COCO. It hashes the compressed bytes before decoding and checks each output's size and SHA-256. If a server ignores a prefix request, Atlas stops reading at the specified length. A nonzero range such as COCO's validation member requires an exact `Content-Range`. RelBench and Speech Commands use whole files selected from the original pins. A local copy of a required input takes precedence over the network.

The SDK methods are `Cache::sample_plan`, `Cache::download_sample` and `Cache::verify_sample`. Samples and their receipts live under `data/samples/<id>/<revision>/<name>/`. They cannot satisfy `make verify ID=…`, which checks the full edition. Keep test examples out of training and tuning. Use full benchmark protocols for reporting scores.

### Kaggle competitions

1. Generate a token at [Kaggle API settings](https://www.kaggle.com/settings/api). Set `KAGGLE_API_TOKEN` in your process environment or put a single `KAGGLE_API_TOKEN=…` line in `.env` at the project root. Alternatively, save the token alone in `~/.kaggle/access_token`. The Rust SDK checks those locations in that order and respects `KAGGLE_CONFIG_DIR`. Keep the token local. The downloader never sources `.env` as a script.
2. Run `make access GROUP=kaggle` for the eight rules links in rank order. Review the rules and join each competition you wish to download on Kaggle. An API token authenticates the account; the account must also have competition access.
3. Run `make check-access` to test access to all eight competitions with that one token, or `make check-access GROUP=ames` for House Prices alone. HTTP 401 indicates a credential problem. For 403, check the rules link and account eligibility. A probe never joins a competition.

```sh
make plan ID=ames
make download ID=ames
make verify ID=ames
```

If a probe reports more than 128 MiB, set `MAX_MIB` to the displayed value on the individual download command. To use Kaggle's own CLI or website, place the unmodified `<competition-slug>.zip` under `data/<id>/`, then run the same download and verify commands. No credential is needed for local import or offline verification. The download does not unpack private files.

Kaggle's original ZIP is stored in `data/raw/<id>/kaggle/`. Atlas checks member paths, required files, CRCs and distinguishing CSV headers or JSONL fields before accepting an archive. Some competitions wrap individual CSVs in their own ZIPs. Checking those needs temporary space for the largest such ZIP. The first SHA-256 is recorded **locally**, not an independent public pin. A changed archive fails offline verification. `Cache::access(id, false)` plans these transfers in Rust; `Cache::download` and `Cache::verify` handle both kinds of source. `Cache::plan` is for fixed public pins.

**House Prices reference:** after downloading `ames`, run `make ames-train` to export the original labelled CSV for `make reference ID=ames`. The Rust reader checks 79 matching predictors, 1,460 positive finite prices, 1,459 blind rows and disjoint, unique IDs. It copies only the labelled file to `data/ames/train.csv` and refuses to replace a different local file. The SDK method is `Cache::export_ames_train()`. With a custom cache the destination is `<DATA_DIR>/ames/train.csv`; the handover Python loader expects the default `data/` location.

### Microsoft Research

For rank 13, read the [MSLR licence and file list](https://www.microsoft.com/en-us/research/project/mslr/). If authorised, set `MSLR_WEB10K_URL` in the environment or `.env` to a direct HTTPS OneDrive link to the ZIP. This link can expire and should stay private. Alternatively, save the original WEB10K file as `data/mslr/MSLR-WEB10K.zip`. Local import needs space for two copies. The WEB30K file is a different workload.

```sh
make check-access GROUP=mslr
make download ID=mslr MAX_MIB=1536
make verify ID=mslr
```

Both routes check Microsoft's published MD5 and ZIP integrity, then record a SHA-256 locally. The receipt uses the public source locator, never the signed download URL. See [`.env.example`](.env.example) for both account settings. The other 41 editions are public, including the selected Hugging Face and OpenML files.

### Inspect a source before modelling

```sh
make download ID=digits
make inventory ID=digits
make download ID=imdb
atlas inventory imdb --check-snapshot --json
```

`inventory` counts records and measures [exact input overlap](BENCHMARKS.md#source-inventories) directly in the original files. It supports `digits`, `news`, `imdb` and `cifar`. For the 170,052,171-byte CIFAR-10 binary archive, use `make plan ID=cifar` then `make download ID=cifar MAX_MIB=163`. Once all four are cached, `make check-inventory ID=all` verifies their measurements offline.

For 20 Newsgroups, `make inventory ID=news` also measures [how cleaning changes exact matches](BENCHMARKS.md#newsgroups-cleaning). The SDK exposes the cleaner as `bench_atlas::inventory::clean_newsgroup(&raw_bytes)`. It expects the original Latin-1 bytes and returns a UTF-8 string.

In Rust, `cache.inventory("imdb")?` returns the partitions, class counts and content audit. `payload_bytes` counts the uncompressed record data, excluding supporting dictionaries, URL lists and archive headers. CIFAR records include the label byte, and Digits records include the label field and CSV separators. Input comparisons exclude those labels.

## 3. Access and failure recovery

- **Competition files:** use `atlas inspect ames` and the [Kaggle guide](DOWNLOADS.md). Sign in through the provider and obtain access before downloading. If a ZIP fails validation, confirm the selected competition and edition. The blind test stays separate from any local holdout.
- **Sign-in page or access denied:** follow the provider's instructions. For a pinned dataset obtained manually, place the exact original archive under the filename shown by `atlas inspect ID` in the planned directory, then use `atlas verify ID`. Verification does not establish permission to redistribute.
- **Interrupted connection:** repeat `download`. A valid partial response resumes the file; a full response starts from zero. If a server keeps returning an incompatible range, move the partial file aside before retrying.
- **Incorrect digest:** check the edition, filename, provider release and archive format. Save a suspect cached file elsewhere for investigation before downloading again. A new pin requires reviewing the source. Hash the outer ZIP for HAR, Olist and RetailRocket, before extraction.

The Kaggle token is sent only to `api.kaggle.com`. Signed storage redirects use a separate request without that token. Never commit API keys, raw observations, sample rows, derived splits or models.

## 4. Prepare data for an experiment with Rust

```sh
make download ID=bike
make prepare ID=bike
make read-split
```

Preparation runs offline. `make prepare ID=p1` processes the nine public workloads sequentially. Allow about 400 MB for their splits in addition to the original files. Use `atlas prepare p1 --dry-run` to inspect paths first. Both `prepare` and `profile` accept `--data-dir` and `--out-dir`.

| File in `data/prepared/bike/hour-2011-2012/` | Use |
|---|---|
| `train.csv`, `test.csv` | Labelled records. Identify the response by **name** (`target`); its position varies across datasets. |
| `train.ids`, `test.ids` | One zero-based source row number per line, in CSV order, excluding headers. For official split files, count the training file first and then the test file. |
| `schema.json` | Column order, storage type and missing cells. An integer may represent a category, such as weekday. |

CSV fields are UTF-8. In numeric and categorical columns, empty fields denote missing data. No scaling or imputation has been fitted. Repeating `prepare` verifies existing splits against the original cache and stops if they changed. Keep transformed versions in a separate directory. `out/bike/profile.json` contains raw file hashes and retrieval dates, row counts, time boundaries, target distributions and output fingerprints.

The [Rust SDK example](examples/read_split.rs) opens the training partition directly in memory. `Cache::prepare` first checks the cache; call `Cache::download` to populate it. `Prepared::train_csv()` and `test_csv()` implement `std::io::Read`. Use `Prepared::indices()` to align a second representation with these rows.

For [Human Activity Recognition](docs/datasets/har/), `make prepare ID=har` also writes `train.groups` and `test.groups`. Each line holds the participant ID for the corresponding CSV record. Use the training IDs to build participant-disjoint validation folds. In the SDK, `Prepared::groups()` returns the IDs in **source order**; index them with `indices()`. Treat IDs only as grouping information.

For [20 Newsgroups](docs/datasets/news/) and [IMDb Reviews](docs/datasets/imdb/), `make prepare ID=news` or `make prepare ID=imdb` writes `text,target` records and `labels.json`. The dictionary maps one-based target codes to training class names. Use a CSV parser: a single post may span many lines or contain quotes, commas or an **empty string**. Keep every record. Newsgroups exports cleaned posts; IMDb exports the original labelled reviews with markup. Access the dictionary in Rust via `prepared.profile().class_names`.

## 5. Run a Rust benchmark

```sh
atlas benchmark all --dry-run
make download ID=movies
make reproduce ID=movies
make download ID=har
make reproduce ID=har
make download ID=news
make reproduce ID=news
make download ID=imdb
make reproduce ID=imdb
make download ID=digits
make reproduce ID=digits
```

`make benchmark ID=movies` fits global and item means; `make benchmark ID=har` fits four activity classifiers. The CLI verifies the original bytes and prepares data in memory. You can skip CSV export. `make reproduce` also checks against the frozen outputs and returns an error on any mismatch outside the [tolerance](BENCHMARKS.md#rust-baselines). Inspect `out/ID/benchmark.json` for your local scores, platform and hashes.

`news` and `imdb` each fit a majority rule, multinomial naive Bayes and a linear classifier. Read `models[].score` for the full test result. `sensitivity` uses the same predictions on a specified subset. For Newsgroups, the SVM's `unfiltered` comparison refits using the original messages. The [text protocol](BENCHMARKS.md#text-classification) explains why those scores differ.

`digits` clusters the whole set. `Cache::benchmark("digits")` returns a `benchmark::Report::Clustering` with per-restart assignment hashes and scores. See the [clustering protocol](BENCHMARKS.md#digits-clustering).

Use `atlas benchmark all --check-snapshot --json` for one result per line, with diagnostics on stderr. Both `--data-dir` and `--out-dir` are supported. To do the same in a Rust project with the `bench-atlas` dependency:

```rust
use bench_atlas::{Cache, benchmark};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cache = Cache::new("data")?;
    cache.download("news")?;
    let scores = benchmark::run(&cache.prepare("news")?)?;
    let difference = benchmark::check_snapshot(&scores)?;
    println!("{} models, max |Δ| {difference:e}", scores.models.len());
    for model in &scores.models {
        if let benchmark::Details::Text { report, .. } = &model.details {
            println!("{}: {:.6} all, {:.6} nonblank", model.model,
                     model.score, report.sensitivity.macro_f1);
        }
    }
    Ok(())
}
```

## 6. Compare with the Python reference

```sh
make setup-reference
make reference ID=bike
make parity ID=bike
make compare GROUP=bike
```

The optional Python reference produces `out/bike/train.csv`, `out/bike/test.csv` and `out/bike/result.json`. `make parity` compares Rust to these local CSVs in row order and saves the checked profile to `out/bike/parity.json`. This keeps the comparison available when `make profile` updates `profile.json`. `make compare` checks the model run against the Linux snapshot. Train on the first CSV, use `target` as the response, and reserve the second CSV for final evaluation. For Bike, the newest 3,476 observations form the test set. Evaluate mean absolute error in rentals per hour. A random split answers a different question.

To use the SDK in another Rust project, add `bench-atlas` from Git, recording the exact revision in your lockfile. See the [minimal example](examples/download.rs) and run `cargo doc --locked --no-deps --open` inside this repository for the API.

## 7. Audit published results offline

With the locked Rust dependencies already cached, choose a workload you have downloaded:

```sh
make download ID=bike
make audit GROUP=bike
```

`make audit` checks the generated site, verifies original files, rebuilds supported profiles and inventories, checks any existing split exports, and refits available Rust baselines. It reads the data and results in place. The aggregate audit requires every published full download. It also checks any locally present registry-only or account archive and names each unavailable entry. A direct ID always requires that dataset. Use `make verify ID=all` for a strict check of all 50 downloads, or `DATA_DIR=/path/to/cache` to select a different cache.

Use `GROUP=p1` for a phase or omit `GROUP` for the entire catalogue. Add `REFERENCE_DIR=out` to also compare P1 cells and require the recorded Mac CSV hashes and rounding counts. For an independent Python run with different CSV formatting, use `make parity ID=p1` to check values and order instead. The [dated audit](AUDIT.md) explains the scope of each result.
