<img align="right" width="88" alt="" src="symbol.webp">

# Digits

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/digits/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Cluster low-resolution scans of handwritten numerals from 13 writers. Each 8 × 8 image records the count of active pixels in each 4 × 4 block of a 32 × 32 bitmap. The 1,797 examples in scikit-learn are the test file of the 5,620-example UCI collection (CC BY 4.0).

**Steward & edition:** E. Alpaydın and C. Kaynak · UCI Optical Recognition of Handwritten Digits, scikit-learn 1.8.0 subset · [Original source](https://archive.ics.uci.edu/dataset/80/optical+recognition+of+handwritten+digits)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Clustering |
| Scale | 1,797 |
| Structure | 1,797 images × 64 features |
| Split | Full set for clustering |
| Primary metric | ARI ↑ · higher is better |
| Source evidence | Measured |

The 8 × 8 images contain integer intensities from 0 to 16. Of 115,008 pixel values, 56,272 are zero (48.93%). Each label occurs 174–183 times. Column 65 is reserved for scoring.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| All | 1,797 | 1,797 | 264,712 |

We compared SHA-256 digests of the original pixel values, excluding labels. All 1,797 inputs are distinct. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

| Label | Images |
|---|---:|
| 0 | 178 |
| 1 | 182 |
| 2 | 177 |
| 3 | 183 |
| 4 | 181 |
| 5 | 182 |
| 6 | 181 |
| 7 | 179 |
| 8 | 174 |
| 9 | 180 |

## 🔬 How to evaluate

Use labels only for scoring. Repeat clustering across seeds.

Read the headerless compressed CSV. Cluster the first 64 columns only. Treat the final digit labels as external evaluation data. Adjusted Rand index compares pairs of assignments without requiring a fixed mapping of cluster numbers to digits. The scikit-learn 1.8 example reports ARI 0.469 with k-means++ and 0.574 with random initialisation, using standardised columns, ten clusters, four restarts and random state 0. Repeat across seeds before ranking either method.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** K-means++. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[scikit-learn 1.8.0 · UCI optical digit recognition test set · terms and attribution](https://archive.ics.uci.edu/dataset/80/optical+recognition+of+handwritten+digits) · 57.5 kB before extraction. Revision: `sklearn-1.8.0`.

From the repository root with Rust and Make:

```sh
make plan ID=digits
make download ID=digits
make verify ID=digits
make inventory ID=digits
```

Cache directory: `data/raw/digits/sklearn-1.8.0/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [digits.csv.gz](https://raw.githubusercontent.com/scikit-learn/scikit-learn/1.8.0/sklearn/datasets/data/digits.csv.gz) · 57523 bytes · SHA-256 `09f66e6debdee2cd2b5ae59e0d6abbb73fc2b0e0185d2e1957e9ebb51e23aa22`

**Integrity check:** The compressed CSV matches digits.csv.gz in scikit-learn 1.8.0. Its decompressed bytes match UCI’s optdigits.tes, including the order of all 1,797 rows. [Verification source](https://pypi.org/project/scikit-learn/1.8.0/).



## 📚 Sources and related work

- [scikit-learn 1.8 · benchmarking K-means on handwritten digits](https://scikit-learn.org/1.8/auto_examples/cluster/plot_kmeans_digits.html)
- [Statistics and edition reference · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_digits.html)
- [Related resource · doi.org](https://doi.org/10.24432/C50P49)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
