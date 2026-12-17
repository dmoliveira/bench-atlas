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
| Source evidence | Measured |

1,166,243 directed citations. Train through 2017, validate 2018, test 2019 onward. Keep transductive results separate.

## 🔬 How to evaluate

Use official temporal splits and record graph direction.

Keep the published node indices fixed. Report whether the entire graph is visible during training, whether reverse edges are added and how self-loops are handled. A feature-only MLP isolates the gain from message passing.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** MLP, GraphSAGE. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Open Graph Benchmark · Stanford SNAP · terms and attribution](https://ogb.stanford.edu/docs/nodeprop/) · 83.06 MB before extraction. Revision: `ogbn-arxiv`.

From the repository root with Rust and Make:

```sh
make plan ID=arxiv
make download ID=arxiv
make verify ID=arxiv
```

Cache directory: `data/raw/arxiv/ogbn-arxiv/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [arxiv.zip](https://snap.stanford.edu/ogb/data/nodeproppred/arxiv.zip) · 83058288 bytes · SHA-256 `49f85c801589ecdcc52cfaca99693aaea7b8af16a9ac3f41dd85a5f3193fe276`



## 📚 Sources and related work

- [Open Graph Benchmark · node property leaderboard](https://ogb.stanford.edu/docs/leader_nodeprop/)
- [Related resource · arxiv.org](https://arxiv.org/abs/2005.00687)
- [Related resource · github.com](https://github.com/snap-stanford/ogb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
