<img align="right" width="88" alt="" src="symbol.webp">

# ESC-50

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/esc/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify environmental sounds such as rain, engines and animal calls from five-second excerpts. The clips are drawn from longer source recordings.

**Steward & edition:** Karol J. Piczak · Freesound contributors · [Original source](https://github.com/karolpiczak/ESC-50)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Audio · Sound classification |
| Scale | 2,000 clips |
| Structure | 50 classes, 40 examples each |
| Split | 5 folds of 400 clips |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | File manifest checked |

Five-second clips. Only metadata inspected. Check non-commercial terms and source licences.

## 🔬 How to evaluate

Use five supplied folds to avoid source recording overlap.

Respect the provided folds, which group clips from the same source recording. Report the mean and spread over all five folds. Review the licence of each original recording and the ESC-50 collection before sharing clips.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Log-mel + linear SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**GitHub** · Audio size unverified. Review the [provider's access conditions](https://github.com/karolpiczak/ESC-50) before following this recipe.

```sh
mkdir -p data && git clone --depth 1 https://github.com/karolpiczak/ESC-50.git data/esc
```

## 📚 Sources and related work

- [Piczak · ESC: Dataset for Environmental Sound Classification](https://doi.org/10.1145/2733373.2806390)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
