<img align="right" width="88" alt="" src="symbol.webp">

# RelBench Amazon

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/rel/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether an active user will stop reviewing products in the next 91 days. This task combines user, product and review tables with time-specific prediction cutoffs.

**Steward & edition:** RelBench team · Amazon review database · [Original source](https://github.com/stanford-star/relbench)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Commerce · Relational |
| Scale | Multiple tables |
| Structure | 3 tables, about 15M rows in total |
| Split | Task-specific temporal tables |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | File manifest checked |

Seven tasks. Churn means no reviews in the next 91 days for a previously active customer. The three Parquet tables total 7,435,026,130 bytes. Churn splits add 24,681,339 bytes.

## 🔬 How to evaluate

Begin with user churn and enforce point-in-time joins.

Construct histories strictly before each query timestamp. A review can be a label at one cutoff and a historical feature later. Record the RelBench version, task name and official temporal partitions.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Point-in-time features + GBDT. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Stanford STAR Lab · RelBench · terms and attribution](https://huggingface.co/datasets/stanford-star/relbench-v1) · 7.46 GB before extraction. Revision: `rel-amazon-21d7284-user-churn`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 24.68 MB

Both manifests and the three official churn task tables. Use these to inspect temporal cutoffs and partitions. Building historical features requires the separate database tables.

```sh
make sample ID=rel
make verify-sample ID=rel
```

Sample directory: `data/samples/rel/rel-amazon-21d7284-user-churn/user-churn-task/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 7.46 GB

From the repository root with Rust and Make:

```sh
make plan ID=rel
make download ID=rel MAX_MIB=7115
make verify ID=rel
```

Cache directory: `data/raw/rel/rel-amazon-21d7284-user-churn/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [db-customer.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/db/customer.parquet) · 27098530 bytes · SHA-256 `b45076392619a3e68c8fe32b0b1b71f11d20b4ba9bf496b0226937fe962a333c`
- [db-product.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/db/product.parquet) · 206232478 bytes · SHA-256 `5420ce6202d2e3488985b40d83e11b14992cb20462a8e2deadc3a89c0aa95141`
- [db-review.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/db/review.parquet) · 7201695122 bytes · SHA-256 `47babb4b585bd81d784b39321d06bfd9fdc9083fba56c2580fe6ca15f93c5f92`
- [manifest.yaml](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/manifest.yaml) · 474 bytes · SHA-256 `979c14e9af28ae804bcabdd690b4929145a46e9f940ab556626bedb3581a192f`
- [user-churn-manifest.yaml](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/tasks/user-churn/manifest.yaml) · 970 bytes · SHA-256 `850ec709b6ff80523ce7c05d60e03545b57f00db15e3d3c4d17b8a595b099e7b`
- [user-churn-test.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/tasks/user-churn/test.parquet) · 1738967 bytes · SHA-256 `a7d86fe285525dddc44289d4f49bc9001a60e34c390ee92a3573bf0753bc6f5e`
- [user-churn-train.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/tasks/user-churn/train.parquet) · 20962875 bytes · SHA-256 `5c36bdc532cf4abe63a9ce037d45f272996e6c908ecf7c471b1ba841785eae7c`
- [user-churn-val.parquet](https://huggingface.co/datasets/stanford-star/relbench-v1/resolve/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon/tasks/user-churn/val.parquet) · 1979497 bytes · SHA-256 `e311618033a8107d6b372c1be31c6354071aba3ed24eefabd1bdaec45fb8f842`

**Integrity check:** The six Parquet checksums are Git LFS SHA-256 identifiers. The two YAML manifests were hashed separately. Local prefixes distinguish database tables from the user-churn task. [Verification source](https://huggingface.co/datasets/stanford-star/relbench-v1/tree/21d7284df2a9621c71f21bc4a1a30b7e8effb8dd/rel-amazon).



## 📚 Sources and related work

- [Robinson et al. · RelBench: A Benchmark for Deep Learning on Relational Databases](https://arxiv.org/abs/2407.20060)
- [Statistics and edition reference · huggingface.co](https://huggingface.co/datasets/stanford-star/relbench-v1/tree/main/rel-amazon)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
