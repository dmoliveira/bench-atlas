<img align="right" width="88" alt="" src="symbol.webp">

# Fashion-MNIST

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/fashion/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Recognise clothing categories from small monochrome product images. The IDX files have the same layout as MNIST but contain apparel, footwear and bags.

**Steward & edition:** Han Xiao, Kashif Rasul and Roland Vollgraf · Zalando Research · [Original source](https://github.com/zalandoresearch/fashion-mnist)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Retail · Vision |
| Scale | 70,000 |
| Structure | 28 × 28 greyscale, 10 classes |
| Split | 60,000 train / 10,000 test |
| Primary metric | Accuracy ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 0 |
| Source evidence | Measured |

7,000 images per class overall. Keep the official train and test archives separate.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**official train / t10k (source ordinals concatenated).** Response: clothing category (0–9).

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 60000 | 10000 |
| Class 0 | 6000 | 1000 |
| Class 1 | 6000 | 1000 |
| Class 2 | 6000 | 1000 |
| Class 3 | 6000 | 1000 |
| Class 4 | 6000 | 1000 |
| Class 5 | 6000 | 1000 |
| Class 6 | 6000 | 1000 |
| Class 7 | 6000 | 1000 |
| Class 8 | 6000 | 1000 |
| Class 9 | 6000 | 1000 |
| CSV bytes | 133012690 | 22199888 |

**Split checks:** 0 shared source row IDs · 0 test rows with an identical training row after projection. [Compared 54950000 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Official 60k / 10k split. Use 784 raw pixels per image.

Keep image and label indices aligned within each official partition. Report raw-pixel, augmented and pretrained pipelines separately. Inspect confusion between shirts, T-shirts and pullovers before interpreting overall accuracy.

### Reference results

| Run | Model | Training | Test | Accuracy |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 60000 | 10000 | 0.860200 |
| macOS arm64 | Extra Trees | 60000 | 10000 | 0.860600 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Official partitions; each pixel is a predictor.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Extra Trees, small CNN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Zalando Research · terms and attribution](https://github.com/zalandoresearch/fashion-mnist) · 30.88 MB before extraction. Revision: `fashion-mnist-2017`.

From the repository root with Rust and Make:

```sh
make plan ID=fashion
make download ID=fashion
make verify ID=fashion
make prepare ID=fashion
```

Cache directory: `data/raw/fashion/fashion-mnist-2017/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [t10k-images-idx3-ubyte.gz](https://raw.githubusercontent.com/zalandoresearch/fashion-mnist/master/data/fashion/t10k-images-idx3-ubyte.gz) · 4422102 bytes · SHA-256 `346e55b948d973a97e58d2351dde16a484bd415d4595297633bb08f03db6a073`
- [t10k-labels-idx1-ubyte.gz](https://raw.githubusercontent.com/zalandoresearch/fashion-mnist/master/data/fashion/t10k-labels-idx1-ubyte.gz) · 5148 bytes · SHA-256 `67da17c76eaffca5446c3361aaab5c3cd6d1c2608764d35dfb1850b086bf8dd5`
- [train-images-idx3-ubyte.gz](https://raw.githubusercontent.com/zalandoresearch/fashion-mnist/master/data/fashion/train-images-idx3-ubyte.gz) · 26421880 bytes · SHA-256 `3aede38d61863908ad78613f6a32ed271626dd12800ba2636569512369268a84`
- [train-labels-idx1-ubyte.gz](https://raw.githubusercontent.com/zalandoresearch/fashion-mnist/master/data/fashion/train-labels-idx1-ubyte.gz) · 29515 bytes · SHA-256 `a04f17134ac03560a47e3764e11b92fc97de4d1bfaf8ba1a3aa29af54cc90845`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/fashion/fashion-mnist-2017/`. `make profile ID=fashion` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=fashion
make parity ID=fashion
make compare GROUP=fashion
```

The labelled CSV splits and score are written to `out/fashion/`.


## 📚 Sources and related work

- [Fashion-MNIST · original paper and task design](https://arxiv.org/abs/1708.07747)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
