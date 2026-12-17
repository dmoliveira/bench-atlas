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

**RelBench v3** · 7.44 GB database + 24.68 MB churn. Review the [provider's access conditions](https://github.com/stanford-star/relbench) before following this recipe.

```sh
python -m pip install 'relbench>=3,<4'
python -c "import relbench; d=relbench.load_dataset('rel-amazon'); t=d.load_task('user-churn'); print({s:len(t.get_table(s).df) for s in ('train','val','test')})"
```

## 📚 Sources and related work

- [Robinson et al. · RelBench: A Benchmark for Deep Learning on Relational Databases](https://arxiv.org/abs/2407.20060)
- [Statistics and edition reference · huggingface.co](https://huggingface.co/datasets/stanford-star/relbench-v1/tree/main/rel-amazon)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
