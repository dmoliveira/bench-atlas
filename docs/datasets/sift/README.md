<img align="right" width="88" alt="" src="symbol.webp">

# SIFT1M

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/sift/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Retrieve nearest neighbours of image descriptors in a million-vector base. The HDF5 edition includes query vectors and exact reference neighbours.

**Steward & edition:** INRIA TEXMEX descriptors · ANN-Benchmarks edition · [Original source](https://ann-benchmarks.com/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Search · Vector retrieval |
| Scale | 1M vectors |
| Structure | 128 dimensions |
| Split | 1M base / 10,000 queries |
| Primary metric | Recall@10 ↑ · higher is better |
| Source evidence | Measured |

Use the HDF5 train, test, neighbors and distances arrays. Tune search depth separately.

## 🔬 How to evaluate

Use Euclidean distance and provided exact neighbours. Record QPS and index bytes.

Use Euclidean distance and retain the provider's ID convention. Report recall at ten together with index size, build cost and query latency percentiles at each search setting. Avoid tuning on the evaluation queries.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Exact kNN vs HNSW. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[ANN-Benchmarks · SIFT1M · terms and attribution](https://ann-benchmarks.com/) · 525.13 MB before extraction. Revision: `sift-128-euclidean`.

From the repository root with Rust and Make:

```sh
make plan ID=sift
make download ID=sift MAX_MIB=501
make verify ID=sift
```

Cache directory: `data/raw/sift/sift-128-euclidean/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [sift-128-euclidean.hdf5](https://ann-benchmarks.com/sift-128-euclidean.hdf5) · 525128288 bytes · SHA-256 `dd6f0a6ed6b7ebb8934680f861a33ed01ff33991eaee4fd60914d854a0ca5984`



## 📚 Sources and related work

- [Aumüller et al. · ANN-Benchmarks](https://arxiv.org/abs/1807.05614)
- [Related resource · github.com](https://github.com/erikbern/ann-benchmarks)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
