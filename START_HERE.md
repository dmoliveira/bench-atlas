# Bench Atlas | AI handover

**Goal** Build a public, reproducible dataset and benchmark repository for comparing scikit-rust, TabRivet and Rust boosting implementations with established Python libraries. Start with P1 on the owner's Apple Silicon Mac. This ZIP contains the initial source tree. It does not contain upstream data or a live GitHub deployment.

## Prompt to give a coding agent

> Work in ~/Codes/AIMl-Projects/bench-atlas. Read START_HERE.md, BENCHMARKS.md and docs/manifest.json. Inspect the existing project and preserve local changes. Validate P1 first, implement the downloader and profiling workflow, then process the remaining datasets in download.rank order. Keep credentials, raw datasets, splits and model artefacts out of Git. Honour each provider's terms and the user's storage limits. Continue independent work if an individual source is gated. Record actual results and blockers separately. Create dmoliveira/bench-atlas, publish its Pages site and release only within the owner's authorisation. Verify the upstream commit, CI, live site and release. Report evidence for each completed step.

## What is here

| Read | Purpose |
|---|---|
| [README](README.md) | Installation, P1 commands and current scores |
| [Priority queue](PRIORITIES.md) | Ranks 1–50 and specifications S01–S15 |
| [Download guide](DOWNLOADS.md) | Commands, access, dimensions, splits, checksums where known, source and secondary links |
| [Comparison rules](BENCHMARKS.md) | Scientific protocol, reference results and implementation checks |
| [Explorer](docs/index.html) | Open directly in a browser or serve docs/ locally |
| [Manifest](docs/manifest.json) | Complete ordered records. Each entry has id, source, metric, protocol, download details and a result or null |

The 50 entries are benchmark workloads. Some are selected subsets of larger collections. A dataset is counted as measured when a source file or a locally loaded table was inspected. This does not imply model training. Nine reference runs exist, all from Linux x86_64. Ames has a fixture test. P2–P5 and S01–S15 are implementation work. The suggested baselines are proposals.

## 1 · Establish a clean baseline

Extract the ZIP into ~/Codes/AIMl-Projects so its single bench-atlas folder lands at the intended path. If that folder exists, extract elsewhere and compare before merging. Check free disk space. Keep the Git root in bench-atlas. From there run the following commands.

```bash
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install -r requirements.txt
python -m unittest -v
python build.py
python atlas.py cancer --export
python -m http.server 8000 -d docs --bind 127.0.0.1
```

Open http://127.0.0.1:8000 in a browser. Check filters, source links and keyboard navigation. Stop the preview server before continuing in that shell.

## 2 · Complete P1

Run `python atlas.py public --export` for the nine sources requiring no competition file. Allow extra space for expanded CSVs. If a bulk run fails, inspect per-ID output and retry the affected loader separately. Verify counts and scores against docs/results.json within documented tolerances. Do not overwrite that reference while testing.

For Ames, follow the competition link and CLI steps in DOWNLOADS.md. Obtain the original train.csv after access is granted. Confirm 1,460 labelled rows, 79 predictors after dropping Id, positive prices and disjoint IDs. Run `python atlas.py ames --export`. Then run `python atlas.py p1`. No blind test scores can be inferred from local holdouts. Update the snapshot builder to support an optional real Ames result before advertising ten measured baselines.

## 3 · Implement the acquisition layer

These interfaces are proposed. The working CLI today is atlas.py.

1. Add list, inspect, download, prepare, profile, verify and benchmark subcommands. Accept a single ID or phase. Provide dry-run and offline modes. Never execute shell commands read from a manifest. Implement typed adapters for HTTPS, Kaggle, Hugging Face, OpenML, bundled data, manual files and specialist SDKs.
2. Preflight terms, versions, expected bytes, free disk and memory. Default to small samples for large workloads. Do not silently initiate full Amazon, Criteo, COCO or multi-GB downloads. Keep the working subset name in every result. Use isolated environments for torch, TensorFlow, scikit-survival, RelBench and other optional stacks.
3. Stream downloads to temporary files. Support retries, validated range resume, atomic rename and SHA-256. Reject HTML error pages, mismatched hashes and unsafe archive paths. Preserve original compressed files where policy allows. Check the exact artefact hashed, including the outer ZIP for HAR, Olist and RetailRocket. The Kaggle --unzip option removes archives, so omit it during hash verification.
4. Use data/raw/<id>/<version>/ and data/prepared/<id>/<version>/ for new adapters. Keep existing P1 cache paths compatible. Write Parquet for tables, CSR for sparse matrices, HDF5 or arrays for vectors, and native media plus indexes for images and audio. Save split IDs before transformations. Add a Rust example reading the same split as Python.
5. Write out/<id>/profile.json with provider, locator, licence link, revision, retrieval UTC, SHA-256, transfer and unpacked sizes, dimensions, types, target distribution, nulls, repeated rows, split sizes, overlap tests and seed. Use aggregate statistics only in public docs. Record blocked, sampled, verified and benchmarked states independently.
6. Test with tiny synthetic fixtures, corrupt downloads, interrupted transfers, duplicate IDs, unknown categories, missing labels, invalid archives and a second offline run. Integration tests must be opt-in. Do not download competition data in public CI.

## 4 · Work through the queue

P1 covers ten core loaders. P2 adds industry tasks. P3 adds scale and research. P4 covers sparse, causal, survival, vector and streaming methods. P5 covers specialist modalities and retrieval. The 15 synthetic entries are separate controlled experiments. Implement the smallest cases first and record skipped large cases. Initial acceptance for each dataset requires a working adapter, a pinned source, schema and leakage tests, reproducible splits, a documented baseline and a profile. An access blocker is not a passing result.

Edit catalogue.psv, downloads.json and synthetic.psv as the sources of truth. Keep catalogue rows grouped by phase in tens. Work order lives in the rank field. Run python build.py to regenerate the manifest, Pages HTML and Markdown tables. The --refresh option replaces the nine-run snapshot. Only use it deliberately.

## 5 · Publish safely

Check the active GitHub owner and whether dmoliveira/bench-atlas already exists. For a new project, the included publish.sh bootstraps this exact snapshot from an extracted directory without .git. It creates a public repository, pushes main, enables Pages from /docs and publishes v0.2.1. Run it only after reviewing the explicit file list and GitHub authorisation. If changes were added, update the tracked list or initialise Git and commit the reviewed files first. With an existing Git repository, the script pushes committed HEAD only. Never force-push or assume another remote is the target.

For an existing upstream clone, use a feature branch and review the diff. Do not create a second repository. Choose a code licence with the owner before asserting redistribution rights. Dataset terms are independent. Keep credentials in the provider's normal local authentication flow. Never print, ingest or commit secrets.

Verify GitHub reports the intended owner and commit, CI passes, the Pages URL returns the catalogue and the release tag points at the reviewed commit. Report the URLs, datasets prepared, unresolved access, disk footprint and next priority.
