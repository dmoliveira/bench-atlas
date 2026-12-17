# Bench Atlas evidence audit · 17 December 2026

**All 50 workloads have Rust acquisition commands.** The ranked access check reached all 59 public files across 41 editions. Full local checks covered 35 public editions and one competition archive. Eight competitions require Kaggle access and one dataset requires Microsoft’s licence. Twelve workloads have reproducible Rust splits; five have measured Rust model results.

Scope: [original handover](https://github.com/dmoliveira/bench-atlas/blob/e1e0a2c14eedbefa36cb75a0e7dc27f2dd5b9e08/START_HERE.md) through the [ranked acquisition queue](PRIORITIES.md). See [access requirements](START_HERE.md#2-plan-the-transfer-then-verify-the-bytes), [pinned sources](sources.json) and the [offline audit](examples/audit.rs).

## Coverage against the handover

| Phase | Reports | Public pins | Verified public pins | Inventories | Prepared splits | Python datasets | Rust datasets | Rust baselines |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| P1 | 10 | 9 | 9 | 0 | 9 | 9 | 1 | 2 |
| P2 | 10 | 4 | 4 | 3 | 3 | 0 | 3 | 10 |
| P3 | 10 | 8 | 5 | 1 | 0 | 0 | 1 | 2 |
| P4 | 10 | 10 | 10 | 0 | 0 | 0 | 0 | 0 |
| P5 | 10 | 10 | 7 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **50** | **41** | **35** | **4** | **12** | **9** | **5** | **14** |

MovieLens appears in both languages. The union is **13 distinct workloads with a measured model**. Inventories cover original records, including unlabelled reviews. Prepared profiles describe supervised splits. Digits uses the complete feature matrix for clustering and reserves labels for scoring.

### Download checks

- **Full public downloads:** `make audit REFERENCE_DIR=out` verified 43 public files totalling **3,893,150,687 bytes**. Lengths, SHA-256 hashes, URLs, provider terms and revisions matched 35 local receipts. Of 43 files, 41 had a retrieval timestamp. Two RCV1 shards were reused after an interrupted transfer before the first receipt was written.
- **Endpoint checks:** `atlas access all --probe --json` returned all ranks 1–50 in order. It read a 16-byte prefix of each public file. Six releases with upstream checksums still need full transfers: HIGGS, RelBench Amazon, Camelyon17, Speech Commands, MVTec AD and COCO. Together they require **49,146,835,079 bytes** before extraction. The 41 public editions total **53,039,985,766 bytes**, including the specified NYC Taxi month, All_Beauty category and Criteo Click Logs shard.
- **Bounded samples:** `make sample ID=all` read 150,328,691 input bytes across those six releases. An offline recheck matched all 13 outputs (**173,568,834 bytes**). Independent checks found 1,000 HIGGS rows, three churn Parquet files and two manifests, 455,954 Camelyon17 metadata rows, 4,890 WAVs, a 900 × 900 image and matching mask, and 36,781 COCO annotations for 5,000 images. These [samples](DOWNLOADS.md#small-downloads) are excluded from full download counts.
- **Account checks:** the authenticated Rossmann transfer passed ZIP integrity checks and a separate SHA-256 recheck. The four CSVs contained 1,017,209 training rows, 41,088 blind-test rows, 1,115 stores and 41,088 submission rows. The other seven competitions and WEB10K still need authorised transfers. A local receipt detects changes since import; Microsoft also publishes an MD5 for WEB10K.
- **Strict check:** `atlas verify all --json` returned **36 receipts, 44 files and 3,900,479,317 bytes**. It reported all 14 missing workloads and returned failure, as required for a partial cache.

| Requirement | Evidence and result |
|---|---|
| Preserve the starting point | All 25 files in the supplied ZIP matched the import commit byte for byte. All 50 IDs, ranks, phases and 15 synthetic specifications matched the current [manifest](docs/manifest.json). The original [nine Linux results](docs/results.json) still have SHA-256 `69c2d54daa720b7bdb8d1fc908274a5d8c812b1331354ccd8ef6f9189f757371`. |
| Central catalogue and research | 50 folders across 27 domains and 30 task labels. Each has a report, HTML page, metadata and statistics consistent with the manifest. Each has a steward, source, further reading, related links, download instructions, split, metric and suggested baseline. Link presence does not establish a verified best solution. [Research notes](research.psv) · [Reports](docs/datasets/) |
| Rust acquisition and integrity | The [downloader](src/download.rs) has a 128 MiB per-workload default limit, a 256 MiB disk reserve, serial ranked batches by default, bounded optional concurrency and [range recovery](src/transfer.rs) for public files. [Account downloads](src/account.rs) validate the original [ZIP and receipt](src/local.rs) before promotion. |
| Inspect original inputs | All [four inventories](docs/source-inventories.json) reproduced: 180,643 records and 352,490,017 uncompressed payload bytes. These cover Newsgroups, IMDb, CIFAR-10 and Digits. |
| Prepare and verify splits | [12 profiles](docs/profiles.json) covered **1,199,793 rows**. All 24 CSVs, 24 ordinal files, two HAR group files and two text dictionaries matched. Each workload's IDs covered its rows once across train and test. HAR additionally had zero shared participants. Matching input values can still cross splits. |
| Validate P1 on Apple Silicon | The [Mac run](docs/reproduction-macos-arm64.json) matched all nine Linux dimensions and **five of nine scores**. Concrete, Bank, Cover and Fashion differed. The Linux run lacks ordered split hashes, so cause remains [open](https://github.com/dmoliveira/bench-atlas/issues/1). Separately, all **97,130,394 ordered cells** compared against the Mac exports passed the [tolerance](BENCHMARKS.md#native-split-audit). Six CSV pairs were byte-identical. Maximum numeric discrepancy: `9.91e-17`. |
| Reproduce experiments | All 14 [Rust baselines](docs/rust-results.json) across MovieLens, HAR, Newsgroups, IMDb and Digits reproduced with maximum absolute score difference **0**. The [text cross-check](docs/text-crosscheck.json) matched 105,128 predictions and 14 confusion matrices. The [Digits cross-check](docs/digits-crosscheck.json) matched 240 partitions and all adjusted Rand scores. This audit refitted the Rust models and used the saved scikit-learn evidence. |
| Publish and test | Public [repository](https://github.com/dmoliveira/bench-atlas), [CI](https://github.com/dmoliveira/bench-atlas/actions/workflows/test.yml) and [Pages](https://dmoliveira.github.io/bench-atlas/). Local checks passed Rust tests, Clippy, five Python tests and 209 generated-file checks. CI uses fixtures and dry runs. Full dataset checks ran locally. |
| Search and SEO | The [sitemap](docs/sitemap.xml) lists 51 canonical URLs. Local Chromium, Firefox and WebKit checks at 390 and 1,366 pixels found six islands, 50 cards and the expected filter counts: 41 public, 35 fully checked, six registry-only, nine requiring account or licence, eight competitions and five Rust benchmark suites. |
| Versioning and distribution | The [v0.3.0 prerelease](https://github.com/dmoliveira/bench-atlas/releases/tag/v0.3.0) points to [`c47b26a`](https://github.com/dmoliveira/bench-atlas/tree/c47b26a60678bff7b1d0ef5170e8f2c97ca39275). Its three downloaded assets matched the tag and GitHub digests. Its manifest has **20** pinned workloads; this audit covers the development version. |
| Local storage and privacy | Approximate allocated space: raw cache 3.6 GiB, prepared data 548 MiB, local results 370 MiB. The Git index contained no `data/`, `out/`, `.env`, `kaggle.json` or `.kaggle/` paths. Source data and individual predictions remain local. |

## Recheck the evidence

From a clone with locked dependencies cached, `make check` validates the repository without upstream datasets. `make test-reference` uses the optional [Python environment](START_HERE.md#6-compare-with-the-python-reference). For local data, run only the commands whose inputs you have obtained:

```sh
make audit GROUP=bike             # One cached workload
make audit GROUP=p2               # Published P2 downloads and available account files
make audit                        # Published full downloads, profiles, inventories and Rust fits
make audit REFERENCE_DIR=out      # Also require the recorded P1 Mac CSV exports
make verify-sample ID=all         # Require all six named samples only
make verify ID=all                # Require every dataset, including private archives
make compare GROUP=p1             # Compare local Python scores to Linux
```

The audit runs offline, checks the generated reports first and never replaces data or local results. It recomputes profiles from verified originals, ignoring local retrieval times. It checks saved exports when present and reports their count. The aggregate audit requires every published full download. Absent registry-only and account archives are listed separately. An incomplete or damaged cache entry fails the audit. A single ID always requires that dataset, and `GROUP=kaggle` requires all eight competitions. Use `make check-access GROUP=all` for live probes.

**Negative checks:** isolated copies of the Cancer workload failed on a one-byte archive change, swapped row IDs, a missing archive and a reference CSV with changed line endings in strict Mac mode. A public cache without a receipt or saved export still reproduced the profile. Account fixtures rejected unsafe nested paths, a different competition's CSV columns, absent required members, a changed archive and the wrong Microsoft MD5. House Prices fixtures also rejected overlapping IDs, invalid prices, extra blind labels and an incomplete split.

## What remains for v1

- **Access and coverage:** check the remaining competitions `ames`, `credit`, `ieee`, `santander`, `porto`, `m5` and `otto` with authorised access. Verify WEB10K and the six largest public releases on a sufficiently large cache volume. Ames has fixture evidence only.
- **Large inputs and formats:** extend task-specific preparation beyond the current 12 splits and Digits clustering. Memory preflight and the proposed Parquet, CSR, vector and media exports remain incomplete.
- **Research:** the 15 synthetic studies are specifications. The requested scikit-rust, TabRivet and Rust boosting comparisons, matched resource measurements, and comprehensive verification of published best solutions are outstanding. Native Atlas classifiers and a scikit-learn prediction check do not establish those comparisons.
- **Release:** no v1 release, arXiv-style manuscript or owner-selected repository code licence was found. Dataset terms remain provider-specific. Before v1, document the final scope, fill missing evidence and publish the paper with methods, dataset characteristics, comparisons and limitations.
