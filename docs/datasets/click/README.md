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

**Hugging Face** · ~315 GB repository storage, subset varies. Review the [provider's access conditions](https://ailab.criteo.com/download-criteo-1tb-click-logs-dataset/) before following this recipe.

```sh
python -m pip install huggingface_hub && python -c "from huggingface_hub import hf_hub_download as f; print(f('criteo/CriteoClickLogs','data/day=2015-02-15/part-00015-99c339d5-fbac-4110-9dcf-75453a61a5c1.c000.snappy.parquet',repo_type='dataset',revision='e11d69ae913b16cdd7387706a2133def0fdc6ced',local_dir='data/click'))"
```

## 📚 Sources and related work

- [DLRM · reference recommendation and click prediction implementation](https://github.com/facebookresearch/dlrm)
- [Related resource · huggingface.co](https://huggingface.co/datasets/criteo/CriteoClickLogs)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
