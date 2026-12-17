<img align="right" width="88" alt="" src="symbol.webp">

# Criteo Click Logs

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/click/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether an advertising impression leads to a click. Continuous inputs coexist with high-cardinality categorical identifiers. The starter recipe selects one Parquet shard.

**Steward & edition:** Criteo AI Lab · Terabyte Click Logs · [Original source](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Advertising · Click prediction |
| Scale | 24 days |
| Structure | 13 numerical and 26 categorical features |
| Split | Proposed days 1–22 train, 23 validation, 24 test |
| Primary metric | Log loss ↓ · lower is better |
| Source evidence | File manifest checked |

Hugging Face snapshot has 24 day partitions. Command gets one Parquet shard only. Use a separate full-scale track.

## 🔬 How to evaluate

Stream partitions in order. Fit categorical dictionaries on training only.

Use the shard for parser and memory checks. For the full protocol stream days in order and freeze the training vocabulary before validation. Report hashing width, missing-value rules and probability clipping alongside log loss.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Hashed logistic regression, DLRM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Criteo AI Lab · Hugging Face · terms and attribution](https://huggingface.co/datasets/criteo/CriteoClickLogs) · 97.08 MB before extraction. Revision: `click-2015-02-15-part-00015-e11d69a`.

From the repository root with Rust and Make:

```sh
make plan ID=click
make download ID=click
make verify ID=click
```

Cache directory: `data/raw/click/click-2015-02-15-part-00015-e11d69a/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [part-00015-99c339d5-fbac-4110-9dcf-75453a61a5c1.c000.snappy.parquet](https://huggingface.co/datasets/criteo/CriteoClickLogs/resolve/e11d69ae913b16cdd7387706a2133def0fdc6ced/data/day=2015-02-15/part-00015-99c339d5-fbac-4110-9dcf-75453a61a5c1.c000.snappy.parquet) · 97084253 bytes · SHA-256 `28e364447b86a1430431fe042a005effabd856348fe29c82ef4700f6ae8ceccc`

**Integrity check:** The SHA-256 is the published Git LFS object ID for a single dated shard. It cannot reproduce a 24-day evaluation. [Verification source](https://huggingface.co/datasets/criteo/CriteoClickLogs/tree/e11d69ae913b16cdd7387706a2133def0fdc6ced/data/day%3D2015-02-15).



## 📚 Sources and related work

- [DLRM · reference recommendation and click prediction implementation](https://github.com/facebookresearch/dlrm)
- [Related resource · huggingface.co](https://huggingface.co/datasets/criteo/CriteoClickLogs)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
