<img align="right" width="88" alt="" src="symbol.webp">

# OGBG-MolHIV

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/mol/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether a compound is active in an HIV replication assay. Atoms are graph nodes and bonds are edges. A scaffold split tests transfer to different chemical structures.

**Steward & edition:** Open Graph Benchmark · MoleculeNet HIV screen · [Original source](https://ogb.stanford.edu/docs/graphprop/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Chemistry · Graphs |
| Scale | 41,127 molecules |
| Structure | 41,127 molecular graphs |
| Split | 32,901 train / 4,113 valid / 4,113 test |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | Measured |

1,443 positives (3.51%). Keep the three scaffold index files intact.

## 🔬 How to evaluate

Use the scaffold split. Compare fingerprint and graph models separately.

Use the official train, validation and test indices and the OGB evaluator. Match atom features, bond handling and ensembling when interpreting the published Multi-RF Fusion + Multi-GNN test ROC-AUC of 0.8476. A screen label does not imply clinical efficacy.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Fingerprint forest, GIN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Open Graph Benchmark · terms and attribution](https://ogb.stanford.edu/docs/graphprop/) · 2.06 MB before extraction. Revision: `ogbg-molhiv`.

From the repository root with Rust and Make:

```sh
make plan ID=mol
make download ID=mol
make verify ID=mol
```

Cache directory: `data/raw/mol/ogbg-molhiv/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [hiv.zip](https://snap.stanford.edu/ogb/data/graphproppred/csv_mol_download/hiv.zip) · 2062527 bytes · SHA-256 `47d747664b9e1653de5aac99bf26c015d88a3daa474f5a32f3fe5c014111375b`



## 📚 Sources and related work

- [Open Graph Benchmark · graph property prediction leaderboard](https://ogb.stanford.edu/docs/leader_graphprop/)
- [Related resource · arxiv.org](https://arxiv.org/abs/2005.00687)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
