# IMDb Reviews

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/imdb/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify positive and negative movie reviews. The labelled corpus uses polarised reviews and controls film overlap across the train and test partitions.

**Steward & edition:** Andrew Maas and collaborators · Stanford AI Lab · [Original source](https://ai.stanford.edu/~amaas/data/sentiment/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Media · Text |
| Scale | 50k labelled |
| Structure | 50,000 labelled reviews, binary |
| Split | 25,000 train / 25,000 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Header checked |

A further 50,000 unlabelled reviews are separate. The full transfer timed out here.

## 🔬 How to evaluate

Use the supplied split. Fit vocabulary on training reviews.

Read the label from the directory, never from the file name or numeric rating. Use the separate unlabelled corpus only in a declared semi-supervised track. Keep tokenisation and truncation rules fixed across models.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** TF-IDF + logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Direct download** · 84.13 MB. Review the [provider's access conditions](https://ai.stanford.edu/~amaas/data/sentiment/) before following this recipe.

```sh
mkdir -p data/imdb
curl -fL --retry 3 -o data/imdb/aclImdb_v1.tar.gz 'https://ai.stanford.edu/~amaas/data/sentiment/aclImdb_v1.tar.gz'
```

## 📚 Sources and related work

- [Maas et al. · Learning Word Vectors for Sentiment Analysis](https://aclanthology.org/P11-1015/)
- [Related resource · huggingface.co](https://huggingface.co/datasets/stanfordnlp/imdb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
