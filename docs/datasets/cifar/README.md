<img align="right" width="88" alt="" src="symbol.webp">

# CIFAR-10

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cifar/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify small colour photographs into ten object categories. The CIFAR-10 binary edition has five training batches and one test batch, each containing 10,000 records. The companion CIFAR-100 release uses a different record layout.

**Steward & edition:** Alex Krizhevsky, Vinod Nair and Geoffrey Hinton · University of Toronto · [Original source](https://www.cs.toronto.edu/~kriz/cifar.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Vision |
| Scale | 60k images |
| Structure | 32 × 32 RGB, 10 classes |
| Split | 50,000 train / 10,000 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Measured |

The binary archive stores one class byte and 3,072 pixel bytes per image. The red, green and blue planes each contain 1,024 row-major values. Each class has 5,000 training and 1,000 test images.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| Train | 50,000 | 50,000 | 153,650,000 |
| Test | 10,000 | 10,000 | 30,730,000 |

We compared SHA-256 digests of the original pixel values, excluding labels. All 60,000 inputs are distinct. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

**Near-duplicates need a different check.** [Barz and Denzler](https://arxiv.org/abs/1902.00423) used feature similarity and visual review to find 286 duplicate test images in training and 39 within test (3.25% combined). Small crops and colour changes can escape exact pixel matching.

| Class | Training | Test |
|---|---:|---:|
| airplane | 5,000 | 1,000 |
| automobile | 5,000 | 1,000 |
| bird | 5,000 | 1,000 |
| cat | 5,000 | 1,000 |
| deer | 5,000 | 1,000 |
| dog | 5,000 | 1,000 |
| frog | 5,000 | 1,000 |
| horse | 5,000 | 1,000 |
| ship | 5,000 | 1,000 |
| truck | 5,000 | 1,000 |

## 🔬 How to evaluate

Separate raw pixels and pretrained embeddings in reports.

Read data_batch_1.bin through data_batch_5.bin for training. Reserve validation images from those batches. Compute any channel normalisation on training images only and keep test_batch.bin for final scoring. Document augmentation and pretraining. A linear probe on pretrained embeddings and a network trained from scratch answer different questions.

**Published comparisons:** the [Toronto baseline](https://www.cs.toronto.edu/~kriz/cifar.html) reports 18% test error without augmentation and 11% with it. [He et al., §4.2 and Table 6](https://arxiv.org/abs/1512.03385) report 6.61% mean test error (standard deviation 0.16 percentage points) for five ResNet-110 runs with random crops and flips. That corresponds to 93.39% mean accuracy. Their best run reached 6.43% error.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Small CNN, linear probe. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Alex Krizhevsky, Vinod Nair and Geoffrey Hinton · University of Toronto · terms and attribution](https://www.cs.toronto.edu/~kriz/cifar.html) · 170.05 MB before extraction. Revision: `cifar-10-binary`.

From the repository root with Rust and Make:

```sh
make plan ID=cifar
make download ID=cifar MAX_MIB=163
make verify ID=cifar
make inventory ID=cifar
```

Cache directory: `data/raw/cifar/cifar-10-binary/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [cifar-10-binary.tar.gz](https://www.cs.toronto.edu/~kriz/cifar-10-binary.tar.gz) · 170052171 bytes · SHA-256 `c4a38c50a1bc5f3a1c5537f2155ab9d68f9f25eb1ed8d9ddda3db29a59bca1dd`

**Integrity check:** The binary edition matches the TensorFlow Datasets size and SHA-256 and the University of Toronto’s published MD5 (c32a1d4ab5d03f1284b67883e8d87530). [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/url_checksums/cifar10.txt).



## 📚 Sources and related work

- [Krizhevsky · Learning Multiple Layers of Features from Tiny Images](https://www.cs.toronto.edu/~kriz/learning-features-2009-TR.pdf)
- [Related resource · arxiv.org](https://arxiv.org/abs/1512.03385)
- [Related resource · arxiv.org](https://arxiv.org/abs/1902.00423)
- [Related resource · huggingface.co](https://huggingface.co/datasets/uoft-cs/cifar10)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
