# IMDb Reviews

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/imdb/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify polarised movie reviews. The labelled corpus includes ratings of 1–4 as negative and 7–10 as positive, with at most 30 reviews per film in each labelled split. Neutral reviews are excluded from the supervised task.

**Steward & edition:** Andrew Maas and collaborators · Stanford AI Lab, Large Movie Review Dataset v1.0 · [Original source](https://ai.stanford.edu/~amaas/data/sentiment/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Media · Text |
| Scale | 50k labelled |
| Structure | 50,000 labelled reviews, binary |
| Split | 25,000 train / 25,000 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Measured |

Each labelled split has 12,500 positive and 12,500 negative reviews. The separate unlabelled corpus contains 50,000 more. Across all three partitions, 98,469 raw review texts are distinct.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| Train | 25,000 | 24,904 | 33,132,823 |
| Test | 25,000 | 24,801 | 32,350,685 |
| Unlabelled | 50,000 | 49,507 | 66,506,794 |

We compared SHA-256 digests of the original text bytes before cleaning, excluding labels. Across all partitions, 1,531 records repeat an input. No identical inputs have conflicting labels. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

**Two kinds of overlap.** 123 of the 25,000 test texts also occur in labelled training, and 269 occur in the unlabelled pool. No test text matches both. The release README describes disjoint movies, but the supplied URL lists share one film ID: 2 training and 23 test reviews. A common film need not imply a common review.

| Class | Training | Test |
|---|---:|---:|
| negative | 12,500 | 12,500 |
| positive | 12,500 | 12,500 |

## 🔬 How to evaluate

Use the supplied split. Fit vocabulary on training reviews.

Derive the target from the pos or neg directory. Exclude filenames, ratings and URL lists from the features. Fit the vocabulary on labelled training data and declare any use of the separate unlabelled corpus. Report official accuracy first and add a sensitivity check excluding repeated test inputs. Keep the two denominators separate.

**Published comparisons:** [Maas et al., Table 2](https://aclanthology.org/P11-1015/) report 87.80% accuracy with binary bag-of-words features and 88.89% with their full model, additional unlabelled reviews and bag-of-words features. [Wang and Manning, Table 3](https://aclanthology.org/P12-2018/) report 91.22% with NB-SVM and bigrams. Match the feature and supervision choices before comparing scores.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** TF-IDF + logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Andrew Maas and collaborators · Stanford AI Lab · terms and attribution](https://ai.stanford.edu/~amaas/data/sentiment/) · 84.13 MB before extraction. Revision: `acl-imdb-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=imdb
make download ID=imdb
make verify ID=imdb
make inventory ID=imdb
```

Cache directory: `data/raw/imdb/acl-imdb-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [aclImdb_v1.tar.gz](https://ai.stanford.edu/~amaas/data/sentiment/aclImdb_v1.tar.gz) · 84125825 bytes · SHA-256 `c40f74a18d3b61f90feba1e17730e0d38e8b97c05fde7008942e91923d1658fe`

**Integrity check:** The Stanford archive matches the TensorFlow Datasets size and SHA-256 for IMDb Reviews v1. [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/datasets/imdb_reviews/checksums.tsv).



## 📚 Sources and related work

- [Maas et al. · Learning Word Vectors for Sentiment Analysis (ACL 2011, §4.3.2 and Table 2)](https://aclanthology.org/P11-1015/)
- [Related resource · aclanthology.org](https://aclanthology.org/P12-2018/)
- [Related resource · aclanthology.org](https://aclanthology.org/2022.acl-long.577/)
- [Related resource · huggingface.co](https://huggingface.co/datasets/stanfordnlp/imdb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
