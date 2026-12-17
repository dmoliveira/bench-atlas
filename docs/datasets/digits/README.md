# Digits

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/digits/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Cluster low-resolution scans of handwritten numerals. The scikit-learn set is a small subset of the optical recognition collection, not the 28 × 28 MNIST benchmark.

**Steward & edition:** Optical digit recognition data from E. Alpaydın and C. Kaynak · scikit-learn subset · [Original source](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Clustering |
| Scale | 1,797 |
| Structure | 1,797 images × 64 features |
| Split | Full set for clustering |
| Primary metric | ARI ↑ · higher is better |
| Source evidence | Measured |

8 × 8 greyscale, ten classes. Use labels only for scoring.

## 🔬 How to evaluate

Use labels only for scoring. Repeat clustering across seeds.

Treat the digit labels only as external evaluation data. Report scaling, initialisation, restarts and seeds. Adjusted Rand index compares pairs of assignments without requiring a fixed mapping of cluster numbers to digits.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** K-means++. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**scikit-learn built in** · Bundled. Review the [provider's access conditions](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html) before following this recipe.

```sh
python -c "from sklearn.datasets import load_digits; print(load_digits().data.shape)"
```

## 📚 Sources and related work

- [scikit-learn · benchmarking K-means on handwritten digits](https://scikit-learn.org/stable/auto_examples/cluster/plot_kmeans_digits.html)
- [Statistics and edition reference · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_digits.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
