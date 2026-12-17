# 20 Newsgroups

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/news/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Assign Usenet messages to one of twenty discussion topics. The by-date release separates early posts from later discussions and removes duplicates. Several computer hardware and operating system groups use closely related vocabulary.

**Steward & edition:** Ken Lang · Jason Rennie’s 20news-bydate edition, hosted by MIT CSAIL · [Original source](https://scikit-learn.org/stable/datasets/real_world.html#the-20-newsgroups-text-dataset)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Media · Text |
| Scale | 18.8k documents |
| Structure | 18,846 documents, 20 topics |
| Split | 11,314 train / 7,532 test |
| Primary metric | Macro-F1 ↑ · higher is better |
| Source evidence | Measured |

The by-date archive contains 18,846 nonempty posts, 35,855,003 bytes before cleaning. Training topics have 377–600 posts each; test topics have 251–399. Fit TF-IDF on the cleaned training posts only.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| Train | 11,314 | 11,314 | 22,054,494 |
| Test | 7,532 | 7,532 | 13,800,509 |

We compared SHA-256 digests of the original text bytes before cleaning, excluding labels. All 18,846 inputs are distinct. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

**What changes after cleaning?** Removing headers, footers and quotations leaves 300 training posts and 215 test posts blank. Of the 226 test posts that now match training, 212 are blank and 14 contain text. Across both splits, 22 distinct cleaned inputs have more than one topic label. A blank post provides no textual evidence of its topic.

The Rust cleaner matched the [scikit-learn 1.8.0 implementation](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_twenty_newsgroups.py#L103-L159) on all 18,846 documents. See the [matched comparison](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#newsgroups-cleaning) for the digest method and scoring rule.

| Class | Training | Test |
|---|---:|---:|
| alt.atheism | 480 | 319 |
| comp.graphics | 584 | 389 |
| comp.os.ms-windows.misc | 591 | 394 |
| comp.sys.ibm.pc.hardware | 590 | 392 |
| comp.sys.mac.hardware | 578 | 385 |
| comp.windows.x | 593 | 395 |
| misc.forsale | 585 | 390 |
| rec.autos | 594 | 396 |
| rec.motorcycles | 598 | 398 |
| rec.sport.baseball | 597 | 397 |
| rec.sport.hockey | 600 | 399 |
| sci.crypt | 595 | 396 |
| sci.electronics | 591 | 393 |
| sci.med | 594 | 396 |
| sci.space | 593 | 394 |
| soc.religion.christian | 599 | 398 |
| talk.politics.guns | 546 | 364 |
| talk.politics.mideast | 564 | 376 |
| talk.politics.misc | 465 | 310 |
| talk.religion.misc | 377 | 251 |

## 🔬 How to evaluate

Use official split and strip headers, footers and quotes.

Use the supplied 20news-bydate-train and 20news-bydate-test directories. Derive labels from the topic directory and keep paths out of the model. Header fields, signatures and repeated quotations can identify a group or author. Clean before fitting the training vocabulary and IDF. Retain empty cleaned posts in the denominator. Inspect per-topic F1. The linked scikit-learn example reports logistic regression accuracy of 0.772 on just four topics. This protocol requires macro-F1 over all twenty.

**Historical context:** [Lang’s NewsWeeder paper (1995)](https://doi.org/10.1016/B978-1-55860-377-6.50048-7) studied filtering netnews for a reader. Predicting the discussion group of a post is a separate task.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** TF-IDF + linear SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[20 Newsgroups · Jason Rennie, MIT CSAIL · terms and attribution](https://scikit-learn.org/stable/datasets/real_world.html#the-20-newsgroups-text-dataset) · 14.46 MB before extraction. Revision: `20news-bydate`.

From the repository root with Rust and Make:

```sh
make plan ID=news
make download ID=news
make verify ID=news
make inventory ID=news
```

Cache directory: `data/raw/news/20news-bydate/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [20news-bydate.tar.gz](https://people.csail.mit.edu/jrennie/20Newsgroups/20news-bydate.tar.gz) · 14464277 bytes · SHA-256 `8f1b2514ca22a5ade8fbb9cfa5727df95fa587f4c87b786e15c759fa66d95610`

**Integrity check:** The MIT archive matches the SHA-256 in scikit-learn 1.8.0 for the by-date edition. [Verification source](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_twenty_newsgroups.py#L59-L64).



## 📚 Sources and related work

- [scikit-learn 1.8 · classification of text documents using sparse features](https://scikit-learn.org/1.8/auto_examples/text/plot_document_classification_20newsgroups.html)
- [Statistics and edition reference · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_20newsgroups.html)
- [Related resource · doi.org](https://doi.org/10.1016/B978-1-55860-377-6.50048-7)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
