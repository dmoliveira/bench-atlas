# Bench Atlas evidence audit · 17 December 2026

**50 workloads are documented. 24 have verified downloads, 12 have reproducible Rust splits, and four have Rust model results.** The project is pre-v1. A download, a proposed baseline and a measured score are different claims.

Scope: [original handover](https://github.com/dmoliveira/bench-atlas/blob/e1e0a2c14eedbefa36cb75a0e7dc27f2dd5b9e08/START_HERE.md) → [audited catalogue and results at `233f9e6`](https://github.com/dmoliveira/bench-atlas/tree/233f9e69387cb2bfd3bf8f299b22199f6b8119cb). The [offline audit command](examples/audit.rs) was added afterwards to repeat the local checks. See the [ranked queue](PRIORITIES.md) for current per-workload status.

## Coverage against the handover

| Phase | Reports | Pinned downloads | Source inventories | Prepared splits | Python reference datasets | Rust datasets | Rust baselines |
|---|---:|---:|---:|---:|---:|---:|---:|
| P1 | 10 | 9 | 0 | 9 | 9 | 1 | 2 |
| P2 | 10 | 4 | 3 | 3 | 0 | 3 | 10 |
| P3 | 10 | 4 | 1 | 0 | 0 | 0 | 0 |
| P4 | 10 | 3 | 0 | 0 | 0 | 0 | 0 |
| P5 | 10 | 4 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **50** | **24** | **4** | **12** | **9** | **4** | **12** |

MovieLens appears in both languages. The union is **12 distinct workloads with a measured model**. Inventories cover original records, including unlabelled reviews. Prepared profiles describe supervised splits. Adding their row counts would double-count observations.

| Requirement | Evidence and result |
|---|---|
| Preserve the starting point | All 25 files in the supplied ZIP matched the import commit byte for byte. All 50 IDs, ranks, phases and 15 synthetic specifications matched the current [manifest](docs/manifest.json). The original [nine Linux results](docs/results.json) still have SHA-256 `69c2d54daa720b7bdb8d1fc908274a5d8c812b1331354ccd8ef6f9189f757371`. |
| Central catalogue and research | 50 folders across 27 domains and 30 task labels. Each has a report, HTML page, metadata and statistics consistent with the manifest. Each has a steward, source, further reading, related links, download instructions, split, metric and suggested baseline. Link presence does not establish a verified best solution. [Research notes](research.psv) · [Reports](docs/datasets/) |
| Rust acquisition and integrity | 24 receipts covered 27 original files, **864,716,554 bytes**. All lengths, SHA-256 hashes, URLs, provider terms and revisions agreed with the [pins](sources.json). All 27 files had retrieval timestamps. The [downloader](src/download.rs) has a 128 MiB default limit, a disk check, bounded concurrency, [range recovery and atomic promotion](src/transfer.rs). Throughput and memory peaks were not benchmarked. |
| Inspect original inputs | All [four inventories](docs/source-inventories.json) reproduced: 180,643 records and 352,490,017 uncompressed payload bytes. These cover Newsgroups, IMDb, CIFAR-10 and Digits. |
| Prepare and verify splits | [12 profiles](docs/profiles.json) covered **1,199,793 rows**. All 24 CSVs, 24 ordinal files, two HAR group files and two text dictionaries matched. Each workload's IDs covered its rows once across train and test. HAR additionally had zero shared participants. Matching input values can still cross splits. |
| Validate P1 on Apple Silicon | The [Mac run](docs/reproduction-macos-arm64.json) matched all nine Linux dimensions and **five of nine scores**. Concrete, Bank, Cover and Fashion differed. The Linux run lacks ordered split hashes, so cause remains [open](https://github.com/dmoliveira/bench-atlas/issues/1). Separately, all **97,130,394 ordered cells** compared against the Mac exports passed the [tolerance](BENCHMARKS.md#native-split-audit). Six CSV pairs were byte-identical. Maximum numeric discrepancy: `9.91e-17`. |
| Reproduce experiments | All 12 [Rust baselines](docs/rust-results.json) across MovieLens, HAR, Newsgroups and IMDb reproduced with maximum absolute score difference **0**. The [scikit-learn cross-check](docs/text-crosscheck.json) matched seven ordered prediction hashes covering 105,128 predictions, both retained test populations and 14 confusion matrices. These are six text baselines and a separate unfiltered SVM comparison. This audit checked the saved scikit-learn evidence; it refitted the Rust models. |
| Publish and test | Public [repository](https://github.com/dmoliveira/bench-atlas), [CI](https://github.com/dmoliveira/bench-atlas/actions/runs/50007452387) and [Pages deployment](https://github.com/dmoliveira/bench-atlas/actions/runs/50007449082) confirmed at `233f9e6`. Local checks passed 31 library tests, one CLI test, two doctests, five Python tests and 207 generated-file checks. CI uses fixtures and dry runs. Full dataset checks ran locally. |
| Search, accessibility and SEO | All 216 public files under `docs/` excluding `.nojekyll` matched the deployed SHA-256 digests. The [sitemap](docs/sitemap.xml) lists 51 canonical URLs. Browser checks covered canonical links, JSON-LD, mobile layout, keyboard search, reset and navigation. The live Rust benchmark filter returned four workloads; `TF-IDF` narrowed them to two. All 50 cards appeared with JavaScript disabled. Search engine indexing was not tested. |
| Versioning and distribution | Seven feature merges and 26 non-merge commits since import at the audited revision. The sole [prerelease, v0.3.0](https://github.com/dmoliveira/bench-atlas/releases/tag/v0.3.0), points to [`c47b26a`](https://github.com/dmoliveira/bench-atlas/tree/c47b26a60678bff7b1d0ef5170e8f2c97ca39275). Its three downloaded assets matched the tag and GitHub digests. Its manifest has **20** pinned workloads; the audited main branch has **24**. |
| Local storage and privacy | Approximate allocated space: raw cache 825 MiB, prepared data 548 MiB, local results 370 MiB. Git history had zero matches for the checked local data, split, credential-file and model paths, or selected private-path and key patterns. This is a scoped scan. Source data and individual predictions remain local. |

## Recheck the evidence

From a clone with locked dependencies cached, `make check` validates the repository without upstream datasets. `make test-reference` uses the optional [Python environment](START_HERE.md#6-compare-with-the-python-reference). For local data, run only the commands whose inputs you have obtained:

```sh
make audit GROUP=bike             # One cached workload
make audit GROUP=p2               # All pinned P2 workloads
make audit                        # All pinned sources, profiles, inventories and Rust fits
make audit REFERENCE_DIR=out      # Also require the recorded P1 Mac CSV exports
make compare GROUP=p1             # Compare local Python scores to Linux
```

The audit runs offline, checks the generated reports first and never replaces data or local results. It recomputes profiles from verified originals, ignoring local retrieval times. It checks saved exports when present and reports their count. An absent pinned input, altered export, inventory mismatch or failed reproduction returns a nonzero exit status. Unpinned entries are listed separately. The audit does not test live URLs, access rights, deployment, or releases.

**Negative checks:** isolated copies of the Cancer workload failed on a one-byte archive change, swapped row IDs, a missing archive and a reference CSV with changed line endings in strict Mac mode. A cache without a receipt or saved export still reproduced the profile. A direct Ames audit failed for lack of a pin. The checks left fixture contents unchanged.

## What remains for v1

- **Access and coverage:** 26 workloads lack native pins, including the eight competitions `ames`, `credit`, `rossmann`, `ieee`, `santander`, `porto`, `m5` and `otto`. No competition data was present. Ames passed a fixture test only. Among the 24 pinned workloads, 12 still need preparation. P3–P5 have no published model runs in this snapshot.
- **Large inputs and formats:** January 2024 NYC Taxi is a pinned monthly slice. Amazon Beauty and Criteo shard instructions are recipes. General-purpose sample creation, memory preflight, authenticated provider adapters and the proposed Parquet, CSR, vector and media exports remain incomplete.
- **Research:** the 15 synthetic studies are specifications. The requested scikit-rust, TabRivet and Rust boosting comparisons, matched resource measurements, and comprehensive verification of published best solutions are outstanding. Native Atlas classifiers and a scikit-learn prediction check do not establish those comparisons.
- **Release:** no v1 release, arXiv-style manuscript or owner-selected repository code licence was found. Dataset terms remain provider-specific. Before v1, document the final scope, fill missing evidence and publish the paper with methods, dataset characteristics, comparisons and limitations.
