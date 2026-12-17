<img align="right" width="88" alt="" src="symbol.webp">

# GloVe-100

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/glove/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Retrieve neighbours of 100-dimensional word embeddings. The benchmark tests an index against reference angular distances rather than semantic similarity labels.

**Steward & edition:** Stanford NLP Group · GloVe embeddings, ANN-Benchmarks partition · [Original source](https://ann-benchmarks.com/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Language · Vector retrieval |
| Scale | 1,183,514 base |
| Structure | 100 dimensions |
| Split | 1,183,514 base / 10,000 queries |
| Primary metric | Recall@10 ↑ · higher is better |
| Source evidence | Measured |

The ANN edition reserves queries from the vocabulary. Handle zero norms explicitly.

## 🔬 How to evaluate

Use angular distance and supplied ground truth. Record QPS and build time.

Check vector norms and the library's angular-distance convention. Normalised inner product can yield the same ranking while returning different distances. Preserve the query partition and state whether queries are batched.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Exact cosine vs HNSW. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[ANN-Benchmarks · GloVe-100 · terms and attribution](https://ann-benchmarks.com/) · 485.41 MB before extraction. Revision: `glove-100-angular`.

From the repository root with Rust and Make:

```sh
make plan ID=glove
make download ID=glove MAX_MIB=463
make verify ID=glove
```

Cache directory: `data/raw/glove/glove-100-angular/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [glove-100-angular.hdf5](https://ann-benchmarks.com/glove-100-angular.hdf5) · 485413888 bytes · SHA-256 `544af1d5e84e112cd4749571dcfd8ca109818a572f850af75a3a09e093a953c4`



## 📚 Sources and related work

- [Pennington, Socher and Manning · GloVe: Global Vectors for Word Representation](https://aclanthology.org/D14-1162/)
- [Related resource · github.com](https://github.com/erikbern/ann-benchmarks)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
