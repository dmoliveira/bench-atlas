<img align="right" width="88" alt="" src="symbol.webp">

# MNIST

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/mnist/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Reduce the dimensionality of greyscale handwritten digits and cluster the resulting representation. This workload measures retained structure rather than supervised digit accuracy.

**Steward & edition:** Yann LeCun, Corinna Cortes and Christopher Burges · OpenML edition · [Original source](https://www.openml.org/d/554)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Dimensionality reduction |
| Scale | 70,000 |
| Structure | 784 pixels, ten digits |
| Split | First 60,000 train / last 10,000 test |
| Primary metric | ARI ↑ · higher is better |
| Source evidence | Measured |

Compare cluster assignments with and without PCA. Record reconstruction error and runtime.

## 🔬 How to evaluate

Fit PCA and clustering on training only. Use labels solely for scoring.

Fit centring, PCA and K-means on training images. Predict cluster membership on held-out images. Choose the component count without looking at test labels and compare against clustering raw pixels at the same restart budget.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** PCA + K-means. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[OpenML · dataset 554 · terms and attribution](https://www.openml.org/d/554) · 127.89 MB before extraction. Revision: `openml-554-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=mnist
make download ID=mnist
make verify ID=mnist
```

Cache directory: `data/raw/mnist/openml-554-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [mnist_784.arff](https://openml.org/data/v1/download/52667/mnist_784.arff) · 127888265 bytes · SHA-256 `418c0a60d2b4abc95db2e2bbf676f3af93ddaf18f79ba3f640624ab57007fb4b`

**Integrity check:** ARFF file 52667 matched the OpenML MD5 (0298d579eb1b86163de7723944c7e495) and contained 70,000 data rows. [Verification source](https://www.openml.org/api/v1/json/data/554).



## 📚 Sources and related work

- [MNIST · OpenML data record 554](https://www.openml.org/d/554)
- [Related resource · huggingface.co](https://huggingface.co/datasets/ylecun/mnist)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
