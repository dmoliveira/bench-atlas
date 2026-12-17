<img align="right" width="88" alt="" src="symbol.webp">

# RCV1-v2

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/rcv1/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Assign multiple topical labels to newswire documents. Sparse term weights and sparse binary topic memberships have very different dimensions.

**Steward & edition:** Reuters and the RCV1-v2 research team · scikit-learn distribution · [Original source](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | News · Multi-label |
| Scale | 804,414 docs |
| Structure | 47,236 sparse predictors, 103 topics |
| Split | 23,149 train / 781,265 test |
| Primary metric | Micro-F1 ↑ · higher is better |
| Source evidence | Published |

One document may have multiple labels. Add macro-F1 for rare topics.

## 🔬 How to evaluate

Tune thresholds on training folds. Never densify.

Preserve the chronological LYRL2004 split and sparse representation. Optimise thresholds on training folds, then report micro-F1 over all decisions and macro-F1 over topics. Document whether hierarchy constraints are applied.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** One-vs-rest SGD. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**scikit-learn** · Cache dependent. Review the [provider's access conditions](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html) before following this recipe.

```sh
python -c "from sklearn.datasets import fetch_rcv1 as f; print(f(data_home='data/rcv1').data.shape)"
```

## 📚 Sources and related work

- [Lewis et al. · RCV1: A New Benchmark Collection for Text Categorization Research](https://www.jmlr.org/papers/volume5/lewis04a/lewis04a.pdf)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
