# CIFAR-10

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cifar/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify small colour photographs into ten object categories. CIFAR-10 uses five training batches and one test batch, unlike the hundred-class companion release.

**Steward & edition:** Alex Krizhevsky, Vinod Nair and Geoffrey Hinton · University of Toronto · [Original source](https://www.cs.toronto.edu/~kriz/cifar.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Vision |
| Scale | 60k images |
| Structure | 32 × 32 RGB, 10 classes |
| Split | 50,000 train / 10,000 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Header checked |

6,000 examples per class overall. Python archive MD5 c58f30108f718f92721af3b95e74349a.

## 🔬 How to evaluate

Separate raw pixels and pretrained embeddings in reports.

Reserve validation images from the training batches. Document crop, flip, normalisation and pretraining choices. A linear probe on pretrained embeddings and a network trained from scratch answer different questions.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Small CNN, linear probe. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Direct download** · 170.50 MB. Review the [provider's access conditions](https://www.cs.toronto.edu/~kriz/cifar.html) before following this recipe.

```sh
mkdir -p data/cifar
curl -fL --retry 3 -o data/cifar/cifar-10-python.tar.gz 'https://www.cs.toronto.edu/~kriz/cifar-10-python.tar.gz'
```

## 📚 Sources and related work

- [Krizhevsky · Learning Multiple Layers of Features from Tiny Images](https://www.cs.toronto.edu/~kriz/learning-features-2009-TR.pdf)
- [Related resource · huggingface.co](https://huggingface.co/datasets/uoft-cs/cifar10)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
