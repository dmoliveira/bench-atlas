# Bench Atlas · manuscript 0.1.0

**[Read in the browser](https://dmoliveira.github.io/bench-atlas/paper/)** · [PDF](https://github.com/dmoliveira/bench-atlas/releases/download/paper-v0.1.0/bench-atlas-paper-v0.1.0.pdf) · [Release files and checksums](https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.1.0)

Diego Marinho de Oliveira · [dmarinho.ai@gmail.com](mailto:dmarinho.ai@gmail.com) · 21 December 2026

This single-author draft describes the collection, how to choose a workload, and which results have been checked. The manuscript tag `paper-v0.1.0` is independent of the software version. For this edition, use the tagged checkout or the standalone bundles below. Later changes to the live catalogue can change counts and results.

## Read, cite or edit

- **HTML** is a single offline-readable file with a contents list, linked references, MathML, embedded figures with text alternatives and keyboard-scrollable tables. The PDF uses numbered citations; HTML uses author and year.
- **Source ZIP:** extract to a new directory and open `main.tex` in a LaTeX editor, or import the ZIP into Overleaf. It includes the sections, bibliography, compiled `main.bbl`, tables and vector figures. Select pdfLaTeX. With TeX Live and `latexmk`, use `latexmk -pdf -no-shell-escape main.tex`. No Python, dataset cache or network access is needed to typeset this bundle.
- **Catalogue TSV:** one record per workload. `pinned_bytes` covers only the named edition. A blank size means no public file pin. `sample_recipe` marks the availability of a bounded development sample. `cache_check` describes one local snapshot. `v9_cases` and `v9_match` refer to a separate GitHub study.
- **Evidence ZIP:** aggregate inputs and analysis scripts. Extract into an empty directory and run `uv run --no-project --python 3.12 --with-requirements paper/requirements.txt python paper/generate.py` there to regenerate the exhibits and TSV. To verify downloaded assets together, run `shasum -a 256 -c SHA256SUMS` in their directory.

```bibtex
@misc{oliveira2026benchatlas,
  author = {de Oliveira, Diego Marinho},
  title = {{Bench Atlas}: A Practical, Multi-Domain Compilation of
           Reproducible Machine-Learning Workloads for Library Evaluation},
  year = {2026},
  note = {Resource paper, draft 0.1.0},
  url = {https://github.com/dmoliveira/bench-atlas/releases/tag/paper-v0.1.0}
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

Edit [main.tex](main.tex), [sections](sections/) or [references.bib](references.bib), then rebuild. [generate.py](generate.py) derives the tables and plots; [build.py](build.py) runs LaTeX and produces the reader and archives. The build checks the paper's denominators, reference fingerprints and anchor targets. `make paper-check` compares HTML excluding embedded SVG bytes, which may vary by platform. Inspect both plots when changing them.

## Trace the evidence

The catalogue and experiments come from [82b309e](https://github.com/dmoliveira/bench-atlas/tree/82b309e8b87e951df0228ac6704c1d86857e134a). The dated cache check and timing runs are recorded separately.

| Exhibit | Inputs and interpretation |
|---|---|
| Coverage, transfer figure, index and TSV | `docs/manifest.json`, `assets/bench-atlas/islands.json`, [cache.json](evidence/cache.json). Full source sizes exclude development samples and restricted archives. |
| Ordered splits and Python scores | `docs/profiles.json`, `docs/results.json`, `docs/reproduction-macos-arm64.json`. The ordered cell comparison is Rust versus Mac Python; the older Linux scores lack split hashes. |
| Rust baselines, sensitivity and Digits figure | `docs/rust-results.json`, `docs/source-inventories.json`, `docs/text-crosscheck.json`, `docs/digits-crosscheck.json`. See the [model and scoring rules](../BENCHMARKS.md). |
| Checked replays | [replay.json](evidence/replay.json). Each row is a complete checked process. One round total is the sum of its five elapsed intervals. |
| Cross-repository reuse | [v9.json](evidence/v9.json). The author's [v9 GitHub report](https://github.com/dmoliveira/scikit-learn-in-rust/tree/80078861dd545602c90263df31d54d1d9f72a147/docs/research/benchatlas-v9) is a software study. Only the `prepared` group establishes ordered split identity. |

### Optional independent checks

To recompute the overlap, `python3 paper/crosswalk.py` fetches only the pinned `screen.jsonl` recording, checks its SHA-256, then prints the grouped counts. Compare the output with `paper/evidence/v9.json`. This step needs network access to GitHub.

For a fresh timing record on macOS or Linux, first obtain `digits`, `har`, `imdb`, `movies` and `news` under the [download guide](../DOWNLOADS.md). Use the same checkout for the release build and the driver. Substitute your processor model and installed RAM:

```sh
make build
python3 paper/replay.py --cpu 'Apple M5 Pro' --ram-gib 64 > my-replay.json
```

The driver sets `RAYON_NUM_THREADS=1`, warms up each suite once, and rotates the order over five serial rounds. A failed snapshot or a 300-second timeout aborts the run. `wall_ns` covers spawn through exit; `peak_bytes` is the individual child's maximum RSS, converted from KiB on Linux. Temporary reports are discarded. `--cache` and `--binary` select other locations. The original record names the measured code revision and binary digest; a rebuild at the paper tag will record that checkout's revision.

For a local availability check after `make build`, use `target/release/atlas verify all --json`. It exits nonzero for a partial cache. The published summary retains workload IDs by verification method and omits paths and receipts. The [17 December audit](../AUDIT.md) predates this check. A verified local receipt is weaker evidence than a public digest, and a missing file is not a failed model result.
