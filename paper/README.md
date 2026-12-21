# Bench Atlas · manuscript 0.3.0

**[Read in the browser](https://dmoliveira.github.io/bench-atlas/paper/)** · [PDF](https://github.com/dmoliveira/bench-atlas/releases/download/paper-v0.3.0/bench-atlas-paper-v0.3.0.pdf) · [Release files and checksums](https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.3.0)

[Diego Marinho de Oliveira](https://dmoliveira.github.io/my-cv-public/cv/human/) · [dmarinho.ai@gmail.com](mailto:dmarinho.ai@gmail.com) · 21 December 2026

**Why did two projects count 32 and 36 ratings of unseen films on the same MovieLens test set?** [TabRivet](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning) reserved 12,000 training ratings for validation. The paper repeats one predictor on the two fitting sets, then tests the explanation across 100 draws. It also follows a solver change in [Scikit-learn in Rust](https://github.com/dmoliveira/scikit-learn-in-rust) and checks what stayed the same across six [Forest Cover benchmark passes](https://dmoliveira.github.io/tabrivet-rust-tabular-deep-learning/benchmarks/?pass=006&vs=tree&split=cover&clock=fit&filter=all&metric=fit&view=line&topic=time).

The manuscript tag `paper-v0.3.0` is independent of the software version. For this edition, use the tagged checkout or the standalone bundles below. Earlier drafts: [0.2.0](https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.2.0) · [0.1.0](https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.1.0).

## Read, cite or edit

- **HTML** is a single offline-readable file with a contents list, linked references, MathML, embedded figures with text alternatives and keyboard-scrollable tables. The PDF uses numbered citations; HTML uses author and year.
- **Source ZIP:** extract to a new directory and open `main.tex` in a LaTeX editor, or import the ZIP into Overleaf. It includes the sections, bibliography, compiled `main.bbl`, tables and vector figures. Select pdfLaTeX. With TeX Live and `latexmk`, use `latexmk -pdf -no-shell-escape main.tex`. No Python, dataset cache or network access is needed to typeset this bundle.
- **Catalogue TSV:** one record per workload. `pinned_bytes` covers only the named edition. A blank size means no public file pin. `sample_recipe` marks the availability of a bounded development sample. `cache_check` describes one local snapshot. `v9_cases` and `v9_match` refer to Scikit-learn in Rust. The three `tabrivet_prepared_*` columns give row counts for the 12 shared exports, excluding the additional grouped Concrete split. A blank there says nothing about TabRivet's other studies.
- **Evidence ZIP:** aggregate inputs and analysis scripts. Extract into an empty directory and run `uv run --no-project --python 3.12 --with-requirements paper/requirements.txt python paper/generate.py` there to regenerate the exhibits and TSV. To verify downloaded assets together, run `shasum -a 256 -c SHA256SUMS` in their directory.

```bibtex
@misc{oliveira2026benchatlas,
  author = {de Oliveira, Diego Marinho},
  title = {{Bench Atlas}: A Practical, Multi-Domain Compilation of
           Reproducible Machine-Learning Workloads for Library Evaluation},
  year = {2026},
  note = {Resource paper, draft 0.3.0},
  url = {https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.3.0}
}
```

Cite the original dataset providers and papers for the workloads you use. The [workload reports](../docs/datasets/) link to them. Archives, credentials, prepared rows and per-example outputs stay outside these bundles. Each provider sets its own access and redistribution terms.

## Build from the repository

Run from the repository root. Use Make, [uv](https://docs.astral.sh/uv/), and TeX Live with pdfLaTeX, BibTeX, `latexmk`, Latin Modern and the standard recommended LaTeX packages. The release build used TeX Live 2026 (TinyTeX-1), Python 3.12 and the packages in [requirements.txt](requirements.txt), including Pandoc 3.9. The first build may fetch tools. The build reads only local evidence and never downloads datasets.

```sh
make paper           # paper/build/main.pdf, main.html, catalogue.tsv and generated/
make paper-site      # copy the checked reader to docs/paper/index.html after edits
make paper-check     # compare against the published reader and build release assets
make paper-package   # assemble just the release under paper/build/release/
```

Without uv, install `paper/requirements.txt` in a Python 3.12 environment and pass `PAPER_PYTHON=python` to Make. CI also compiles the source ZIP in isolation. The numerical tables, chart data and citations should agree across systems. Fonts, rendering libraries and TeX versions can affect binary output.

Edit [main.tex](main.tex), [sections](sections/) or [references.bib](references.bib), then rebuild. [generate.py](generate.py) derives the tables and plots; [build.py](build.py) runs LaTeX and produces the reader and archives. The build checks the paper's denominators, reference fingerprints and anchor targets. `make paper-check` compares HTML excluding embedded SVG bytes, which may vary by platform. Inspect the figures and their text alternatives when changing them.

## Trace the evidence

The Atlas catalogue and fitted baselines come from [82b309e](https://github.com/dmoliveira/bench-atlas/tree/82b309e8b87e951df0228ac6704c1d86857e134a). The dated cache check, timing runs and the author's GitHub software studies are recorded separately.

| Exhibit | Inputs and interpretation |
|---|---|
| MovieLens, Figure 1 and Table 1 | [validation.json](evidence/validation.json) holds the reconstructed partitions as digests, counts by film history and the 100 paired comparisons. The item-mean experiment is new to this paper. It uses TabRivet’s split, not its fitted network. |
| Energy Efficiency | [First GitHub study](https://github.com/dmoliveira/scikit-learn-in-rust/tree/80078861dd545602c90263df31d54d1d9f72a147/docs/research/benchatlas-746357ff) and [v9](https://github.com/dmoliveira/scikit-learn-in-rust/tree/80078861dd545602c90263df31d54d1d9f72a147/docs/research/benchatlas-v9). The `energy` records in [v9.json](evidence/v9.json) preserve all five folds. `baseline` and `rust` denote the earlier and revised Rust builds. The scores are means of heating and cooling RMSE; `ridge_errors` are maximum absolute prediction gaps against an augmented least-squares solution. |
| Coverage, transfer figure, index and TSV | `docs/manifest.json`, `assets/bench-atlas/islands.json`, [cache.json](evidence/cache.json). Full source sizes exclude development samples and restricted archives. |
| Ordered splits and Python scores | `docs/profiles.json`, `docs/results.json`, `docs/reproduction-macos-arm64.json`. The ordered cell comparison is Rust versus Mac Python; the older Linux scores lack split hashes. |
| Rust baselines, sensitivity and Digits figure | `docs/rust-results.json`, `docs/source-inventories.json`, `docs/text-crosscheck.json`, `docs/digits-crosscheck.json`. See the [model and scoring rules](../BENCHMARKS.md). |
| Checked replays | [replay.json](evidence/replay.json). Each row is a complete checked process. One round total is the sum of its five elapsed intervals. |
| Cross-repository reuse | [v9.json](evidence/v9.json). The author's [v9 GitHub report](https://github.com/dmoliveira/scikit-learn-in-rust/tree/80078861dd545602c90263df31d54d1d9f72a147/docs/research/benchatlas-v9) is a software study. Only the `prepared` group establishes ordered split identity. |
| Concrete, paired scores and Forest Cover | [tabrivet.json](evidence/tabrivet.json) holds scores by seed, paired percentile ranges, partition digests, the six sets of fit times and pass 006 costs. [validation.json](evidence/validation.json) independently reconstructs the partitions and counts test rows sharing a concrete mixture. |

### Reconstruct MovieLens

With the [MovieLens 100K](https://grouplens.org/datasets/movielens/100k/) archive already in the Atlas cache, run `make prepare ID=movies` from the checkout. The check below needs only the resulting `data/prepared/movies/ml-100k/` files. From the evidence ZIP, replace `data/prepared` with the path to those prepared exports.

```sh
uv run --no-project --python 3.12 --with numpy==2.3.5 --with pandas==2.2.3 --with scikit-learn==1.8.0 python paper/validation.py data/prepared --movies-only > my-movies.json
```

Compare the `movies` object with [validation.json](evidence/validation.json). The position in `draws` is the split seed, starting at zero. Seed 42 gives 36 fallback predictions and RMSE 1.037612 versus 32 and 1.033411 for the full fit. Divide `seen_delta_sse` by `total_delta_sse` for the share of the net increase attributable to films present in both fits. The expected count, 39.26, uses the exact probability of losing all of a film's training ratings in a uniform draw of 12,000. The 100 draws describe variation on this one test set.

To reconstruct all 12 prepared workloads plus the second Concrete split, omit `--movies-only` and supply all the prepared files named in `docs/profiles.json`. Compare the result with the entire validation record. [validation.py](validation.py) checks the CSV, ID and group-file digests, applies the split rules, then compares the ordered IDs of each partition with the TabRivet record. Neither audit fits the original TabRivet networks.

### Trace the TabRivet comparisons

```sh
python3 paper/tabrivet.py > my-tabrivet.json
diff -u paper/evidence/tabrivet.json my-tabrivet.json
```

This optional extraction uses Python 3.12 and the standard library. It reads nine SHA-256-pinned public records from [TabRivet at fa467c8a](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/tree/fa467c8a563f0788e9ccd40168814538ee3261f0/benchmarks/bench_atlas). For an offline copy at that revision, add `--checkout /path/to/TabRivet`. The [protocol](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/blob/fa467c8a563f0788e9ccd40168814538ee3261f0/benchmarks/bench-atlas-protocol.md) calls for Atlas `0b742aa`. Its `docs/profiles.json` matches the paper snapshot byte for byte.

- **Table 6:** [tabrivet.py](tabrivet.py) recomputes the full-test gaps from three primary scores per model. The 2.5th and 97.5th percentiles come from the [paired resampling analysis](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/blob/fa467c8a563f0788e9ccd40168814538ee3261f0/benchmarks/bench_atlas/sensitivity.md). Recomputing those percentiles requires the original per-row predictions or new fits. `mixtures` is a different split of `concrete`.
- **Figure 3 and Table 7:** for each [pass](https://github.com/dmoliveira/tabrivet-rust-tabular-deep-learning/tree/fa467c8a563f0788e9ccd40168814538ee3261f0/benchmarks/bench_atlas/cycles), match the recorded inputs, engine, seed, prediction digest and primary score to the original study. The 196 main fits and 31 follow-ups recur in all six passes. For Forest Cover, compare the median over seeds with the archived dashboard. Pass 006 measured `7763b03`. Fit includes different input work by model; the XGBoost prediction call builds a new DMatrix. These are descriptive costs on a shared machine.

### Reconstruct Energy Efficiency

The [first comparison](https://github.com/dmoliveira/scikit-learn-in-rust/tree/80078861dd545602c90263df31d54d1d9f72a147/docs/research/benchatlas-746357ff) used Rust builds [`fdfa4413`](https://github.com/dmoliveira/scikit-learn-in-rust/commit/fdfa44132d8e16ef243500d90043070a6d5f2d42) and [`746357ff`](https://github.com/dmoliveira/scikit-learn-in-rust/commit/746357ff5d2c89526159cd8992f02e01809f7c1a) and scikit-learn 1.10.0. The [change to multi-output ridge](https://github.com/dmoliveira/scikit-learn-in-rust/commit/9c508c258615a633bbce53972224c7d5ae8f58d6) introduced a shared Cholesky factorisation for qualifying inputs.

To check the reference without building Rust, use the original [UCI Energy Efficiency](https://archive.ics.uci.edu/dataset/242/energy+efficiency) `energy.zip` (76,321 bytes). Run this from the repository or the unpacked evidence ZIP, substituting your local archive path:

```sh
uv run --no-project --python 3.12 --with numpy==2.3.5 --with scikit-learn==1.8.0 python paper/check_energy.py data/raw/energy/uci-242/energy.zip
```

[The script](check_energy.py) checks the archive, keeps each of the 12 shapes together and matches the five sets of standardised inputs and held-out targets to the recorded bytes. It solves the augmented least-squares problem and checks each load's RMSE against the recorded revised Rust and scikit-learn errors (absolute tolerance `1e-8`). Fold 3 holds out two shapes, 128 designs. Expect heating RMSE `1.527755`, cooling RMSE `2.142892` and mean `1.835323`. This reconstruction uses the Atlas Python versions. The maximum prediction gaps in Table 2 come from the original study; its instructions describe how to rerun both Rust builds.

### Other optional checks

To retrace the solver comparison and workload overlap, run `python3 paper/crosswalk.py` and compare its output with `paper/evidence/v9.json`. This optional step fetches the two `screen.jsonl` recordings from GitHub and verifies both SHA-256 digests. It checks the recorded inputs, targets, outputs and numerical gaps across study editions. Energy matches Atlas at the source-file level. Its grouped splits and fits are from the Rust studies and do not enter the 13 Atlas workload count.

For a fresh timing record on macOS or Linux, first obtain `digits`, `har`, `imdb`, `movies` and `news` under the [download guide](../DOWNLOADS.md). Use the same checkout for the release build and the driver. Substitute your processor model and installed RAM:

```sh
make build
python3 paper/replay.py --cpu 'Apple M5 Pro' --ram-gib 64 > my-replay.json
```

The driver sets `RAYON_NUM_THREADS=1`, warms up each suite once, and rotates the order over five serial rounds. A failed snapshot or a 300-second timeout aborts the run. `wall_ns` covers spawn through exit; `peak_bytes` is the individual child's maximum RSS, converted from KiB on Linux. Temporary reports are discarded. `--cache` and `--binary` select other locations. The original record names the measured code revision and binary digest; a rebuild at the paper tag will record that checkout's revision.

For a local availability check after `make build`, use `target/release/atlas verify all --json`. It exits nonzero for a partial cache. The published summary retains workload IDs by verification method and omits paths and receipts. The [17 December audit](../AUDIT.md) predates this check. A verified local receipt is weaker evidence than a public digest, and a missing file is not a failed model result.

## Papers that informed the presentation

| Paper and venue recognition | Editorial choice in this draft |
|---|---|
| Koch et al., [Reduced, Reused and Recycled](https://datasets-benchmarks-proceedings.neurips.cc/paper_files/paper/2021/file/3b8a614226a953a8cd9526fca6fe9ba5-Paper-round2.pdf) · [NeurIPS 2021 Datasets & Benchmarks Best Paper](https://neurips.cc/virtual/2021/poster/29818) | Define the unit and denominator for each analysis. A workload, a split and a repeated fit answer different questions. |
| Ethayarajh et al., [Understanding Dataset Difficulty](https://proceedings.mlr.press/v162/ethayarajh22a/ethayarajh22a.pdf) · [ICML 2022 Outstanding Paper](https://icml.cc/virtual/2022/awards_detail) | Show the central comparison on the first page and break an aggregate result down by examples. |
| Amos et al., [Never Train from Scratch](https://proceedings.iclr.cc/paper_files/paper/2024/file/07cf32cf61224da628157b7ed0ce994a-Paper-Conference.pdf) · [ICLR 2024 Outstanding Paper](https://blog.iclr.cc/2024/05/06/iclr-2024-outstanding-paper-awards/) | Isolate one training choice before interpreting a difference between models. |
| Kirk et al., [The PRISM Alignment Dataset](https://proceedings.neurips.cc/paper_files/paper/2024/file/be2e1b68b44f2419e19f6c35a1b8cf35-Paper-Datasets_and_Benchmarks_Track.pdf) · [NeurIPS 2024 Datasets & Benchmarks Best Paper](https://blog.neurips.cc/2024/12/10/announcing-the-neurips-2024-best-paper-awards/) | Explain how observations relate to people and show how a data resource supports distinct case studies. |
