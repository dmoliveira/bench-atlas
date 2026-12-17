<img align="right" width="88" alt="" src="symbol.webp">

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
| Missing cells | 0 |
| Repeated rows | 418 |
| Source evidence | Measured |

Each labelled split has 12,500 positive and 12,500 negative reviews. The separate unlabelled corpus contains 50,000 more. Across all three partitions, 98,469 raw review texts are distinct.

Repeated rows count additional copies of an identical **text and target** pair in the labelled splits. The 50,000 unlabelled reviews are excluded from this count and all model fitting.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| Train | 25,000 | 24,904 | 33,132,823 |
| Test | 25,000 | 24,801 | 32,350,685 |
| Unlabelled | 50,000 | 49,507 | 66,506,794 |

We compared SHA-256 digests of the original text bytes before cleaning, excluding labels. Across all partitions, 1,531 records repeat an input. No identical inputs have conflicting labels. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

**Two kinds of overlap.** 123 of the 25,000 test texts also occur in labelled training, and 269 occur in the unlabelled pool. No test text matches both. The release README describes disjoint movies, but the supplied URL lists share one film ID: 2 training and 23 test reviews. A common film need not imply a common review.

**Prepared splits:** official labelled reviews · unlabelled pool excluded. The splits share no source row IDs. All 123 test reviews matching training text also match its label. [Split fingerprints](stats.json).

## 🔬 How to evaluate

Use the supplied split. Fit vocabulary on training reviews.

Derive the target from the pos or neg directory. Exclude filenames, ratings and URL lists from the features. Fit the vocabulary on labelled training data and declare any use of the separate unlabelled corpus. Report official accuracy first and add a sensitivity check excluding repeated test inputs. Keep the two denominators separate.

**Published comparisons:** [Maas et al., Table 2](https://aclanthology.org/P11-1015/) report 87.80% accuracy with binary bag-of-words features and 88.89% with their full model, additional unlabelled reviews and bag-of-words features. [Wang and Manning, Table 3](https://aclanthology.org/P12-2018/) report 91.22% with NB-SVM and bigrams. Match the feature and supervision choices before comparing scores.

### Rust baseline results

We scored all 25,000 test reviews. The last column rescores the same predictions on 24,877 reviews without an exact text match in labelled training.

| Model | Correct | Accuracy ↑ | Unmatched accuracy ↑ |
|---|---:|---:|---:|
| Training majority | 12,500 | 0.500000 | 0.498653 |
| Multinomial NB | 20,346 | 0.813840 | 0.813523 |
| TF-IDF + logistic regression | 22,214 | 0.888560 | 0.888532 |

**How much did exact matches matter?** Logistic regression got 110 of 123 matching reviews right. Removing these reviews from scoring reduced accuracy by 0.002842 percentage points. We kept the model and its 44,770-term training vocabulary fixed. Retraining on deduplicated data would answer a different question.

**TF-IDF + logistic regression by class** · labels are assigned alphabetically from training directories, starting at 1.

| ID | Class | Train | Test | Precision | Recall | F1 |
|---:|---|---:|---:|---:|---:|---:|
| 1 | negative | 12,500 | 12,500 | 0.890 | 0.886 | 0.888 |
| 2 | positive | 12,500 | 12,500 | 0.887 | 0.891 | 0.889 |

We independently checked the ordered predictions, retained test IDs and both confusion matrices for each model against a scikit-learn 1.8.0 run. [Verification hashes](../../text-crosscheck.json) · [Fitting and scoring rules](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#text-classification).

Run `make reproduce ID=imdb` to check the split hashes and scores against this macos-aarch64 run. [Methods and limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).

**Next comparison:** Add bigrams to the training vocabulary. Keep the labelled split and classifier fixed to isolate the effect of the features.

## 📦 Access and preparation


[Andrew Maas and collaborators · Stanford AI Lab · terms and attribution](https://ai.stanford.edu/~amaas/data/sentiment/) · 84.13 MB before extraction. Revision: `acl-imdb-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=imdb
make download ID=imdb
make verify ID=imdb
make inventory ID=imdb
make prepare ID=imdb
make reproduce ID=imdb
```

Cache directory: `data/raw/imdb/acl-imdb-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [aclImdb_v1.tar.gz](https://ai.stanford.edu/~amaas/data/sentiment/aclImdb_v1.tar.gz) · 84125825 bytes · SHA-256 `c40f74a18d3b61f90feba1e17730e0d38e8b97c05fde7008942e91923d1658fe`

**Integrity check:** The Stanford archive matches the TensorFlow Datasets size and SHA-256 for IMDb Reviews v1. [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/datasets/imdb_reviews/checksums.tsv).

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/imdb/acl-imdb-v1/`. `make profile ID=imdb` computes statistics without exporting data.

Use a CSV reader that preserves multiline UTF-8 fields. The columns are `text,target`, with the target dictionary in `labels.json`. The text preserves the provider's original markup. Filenames, ratings and film URLs are excluded.



## 📚 Sources and related work

- [Maas et al. · Learning Word Vectors for Sentiment Analysis (ACL 2011, §4.3.2 and Table 2)](https://aclanthology.org/P11-1015/)
- [Related resource · aclanthology.org](https://aclanthology.org/P12-2018/)
- [Related resource · aclanthology.org](https://aclanthology.org/2022.acl-long.577/)
- [Related resource · huggingface.co](https://huggingface.co/datasets/stanfordnlp/imdb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
