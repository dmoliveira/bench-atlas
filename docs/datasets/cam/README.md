<img align="right" width="88" alt="" src="symbol.webp">

# Camelyon17

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cam/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Identify lymph node image patches containing tumour tissue across hospitals. Scanner and staining differences provide a test of distribution shift.

**Steward & edition:** WILDS team · CAMELYON17 challenge data · [Original source](https://wilds.stanford.edu/leaderboard/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Vision |
| Scale | 455k+ patches |
| Structure | 455,954 patches of 96 × 96 pixels |
| Split | 302,436 train / 33,560 ID validation / 34,904 OOD validation / 85,054 test |
| Primary metric | OOD accuracy ↑ · higher is better |
| Source evidence | Published |

Five hospitals. Report out-of-distribution test accuracy separately from in-distribution validation.

## 🔬 How to evaluate

Evaluate on held-out hospitals. Declare pretraining.

Keep hospital and slide groupings intact. Tune on the designated validation domains. WILDS reports 82.0% test accuracy for an augmented DenseNet121 and 96.5% for a pretrained CLIP ViT-L; training resources differ.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** DenseNet121. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**WILDS v1.0 data** · ≈10.66 GB. Review the [provider's access conditions](https://wilds.stanford.edu/leaderboard/) before following this recipe.

```sh
python -m pip install wilds
python -c "from wilds import get_dataset; d=get_dataset(dataset='camelyon17',root_dir='data',download=True); print(len(d))"
```

## 📚 Sources and related work

- [WILDS · official out-of-distribution leaderboard](https://wilds.stanford.edu/leaderboard/)
- [Statistics and edition reference · github.com](https://github.com/p-lambda/wilds/blob/main/wilds/datasets/camelyon17_dataset.py)
- [Related resource · arxiv.org](https://arxiv.org/abs/2012.07421)
- [Related resource · github.com](https://github.com/p-lambda/wilds)
- [Related resource · huggingface.co](https://huggingface.co/datasets/pangwei/wilds-camelyon17)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
