<img align="right" width="88" alt="" src="symbol.webp">

# OGBN-Arxiv

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/arxiv/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict the subject area of computer science papers from document features and citation links. Publication year defines the temporal partitions.

**Steward & edition:** Open Graph Benchmark · Microsoft Academic Graph subset · [Original source](https://ogb.stanford.edu/docs/nodeprop/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Science · Node classification |
| Scale | 169,343 papers |
| Structure | 128 features, 40 topics |
| Split | 90,941 train / 29,799 valid / 48,603 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Published |

1,166,243 directed citations. Train through 2017, validate 2018, test 2019 onward. Keep transductive results separate.

## 🔬 How to evaluate

Use official temporal splits and record graph direction.

Keep the published node indices fixed. Report whether the entire graph is visible during training, whether reverse edges are added and how self-loops are handled. A feature-only MLP isolates the gain from message passing.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** MLP, GraphSAGE. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Optional Python package** · OGB archive, check before fetching. Review the [provider's access conditions](https://ogb.stanford.edu/docs/nodeprop/) before following this recipe.

```sh
python -m pip install ogb && python -c "from ogb.nodeproppred import NodePropPredDataset; d=NodePropPredDataset(name='ogbn-arxiv',root='data/arxiv'); print(d.get_idx_split().keys())"
```

## 📚 Sources and related work

- [Open Graph Benchmark · node property leaderboard](https://ogb.stanford.edu/docs/leader_nodeprop/)
- [Related resource · arxiv.org](https://arxiv.org/abs/2005.00687)
- [Related resource · github.com](https://github.com/snap-stanford/ogb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
