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
| Source evidence | Published |

Compare cluster assignments with and without PCA. Record reconstruction error and runtime.

## 🔬 How to evaluate

Fit PCA and clustering on training only. Use labels solely for scoring.

Fit centring, PCA and K-means on training images. Predict cluster membership on held-out images. Choose the component count without looking at test labels and compare against clustering raw pixels at the same restart budget.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** PCA + K-means. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**scikit-learn** · Cache dependent. Review the [provider's access conditions](https://www.openml.org/d/554) before following this recipe.

```sh
python -c "from sklearn.datasets import fetch_openml; print(fetch_openml(data_id=554,data_home='data/mnist',as_frame=False).data.shape)"
```

## 📚 Sources and related work

- [MNIST · OpenML data record 554](https://www.openml.org/d/554)
- [Related resource · huggingface.co](https://huggingface.co/datasets/ylecun/mnist)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
