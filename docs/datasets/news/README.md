<img align="right" width="88" alt="" src="symbol.webp">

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
| Missing cells | 0 |
| Repeated rows | 475 |
| Source evidence | Measured |

The by-date archive contains 18,846 nonempty posts, 35,855,003 bytes before cleaning. Training topics have 377–600 posts each; test topics have 251–399. Fit TF-IDF on the cleaned training posts only.

Repeated rows count additional copies of an identical **text and target** pair in the labelled splits. A cleaned post with no text is an observed empty string. It stays in the evaluation.

### Measured source inventory

| Partition | Records | Distinct inputs | Uncompressed bytes |
|---|---:|---:|---:|
| Train | 11,314 | 11,314 | 22,054,494 |
| Test | 7,532 | 7,532 | 13,800,509 |

We compared SHA-256 digests of the original text bytes before cleaning, excluding labels. All 18,846 inputs are distinct. [Audit method](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#source-inventories) · [Full counts](stats.json).

**What changes after cleaning?** Removing headers, footers and quotations leaves 300 training posts and 215 test posts blank. Of the 226 test posts that now match training, 212 are blank and 14 contain text. Across both splits, 22 distinct cleaned inputs have more than one topic label. A blank post provides no textual evidence of its topic.

The Rust cleaner matched the [scikit-learn 1.8.0 implementation](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_twenty_newsgroups.py#L103-L159) on all 18,846 documents. See the [matched comparison](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#newsgroups-cleaning) for the digest method and scoring rule.

**Prepared splits:** official by-date split · headers, footers and quotes removed. The splits share no source row IDs. Of the 226 test posts matching a cleaned training input, 206 also match its topic label. [Split fingerprints](stats.json).

## 🔬 How to evaluate

Use official split and strip headers, footers and quotes.

Use the supplied 20news-bydate-train and 20news-bydate-test directories. Derive labels from the topic directory and keep paths out of the model. Header fields, signatures and repeated quotations can identify a group or author. Clean before fitting the training vocabulary and IDF. Retain empty cleaned posts in the denominator. Inspect per-topic F1. The linked scikit-learn example reports logistic regression accuracy of 0.772 on just four topics. This protocol requires macro-F1 over all twenty.

**Historical context:** [Lang’s NewsWeeder paper (1995)](https://doi.org/10.1016/B978-1-55860-377-6.50048-7) studied filtering netnews for a reader. Predicting the discussion group of a post is a separate task.

### Rust baseline results

We scored all 7,532 test posts across 20 topics. The last column rescores the same predictions on 7,317 posts that are nonblank after cleaning.

| Model | Correct | Macro-F1 ↑ | Nonblank macro-F1 ↑ |
|---|---:|---:|---:|
| Training majority | 399 | 0.005031 | 0.005060 |
| Multinomial NB | 4,672 | 0.589002 | 0.606572 |
| TF-IDF + linear SVM | 5,241 | 0.688108 | 0.703696 |

**What did cleaning change?** With headers, signatures and quotes retained, the same linear SVM procedure scored 0.851664 macro-F1. We refitted the vocabulary and classifier on the same training posts. The unfiltered model alone got 1,417 posts right, while the cleaned model alone got 194 right. Metadata and quoted replies can identify a topic.

**Do blank posts explain the gap?** On the same 7,317 nonblank posts, the unfiltered model still scored 0.852045 versus 0.703696 after cleaning. Of 224 test posts with no terms in the cleaned 39,423-term vocabulary, 215 were blank. The other 9 stay in the nonblank comparison.

**TF-IDF + linear SVM by class** · labels are assigned alphabetically from training directories, starting at 1.

| ID | Class | Train | Test | Precision | Recall | F1 |
|---:|---|---:|---:|---:|---:|---:|
| 1 | alt.atheism | 480 | 319 | 0.311 | 0.514 | 0.388 |
| 2 | comp.graphics | 584 | 389 | 0.642 | 0.725 | 0.681 |
| 3 | comp.os.ms-windows.misc | 591 | 394 | 0.638 | 0.612 | 0.624 |
| 4 | comp.sys.ibm.pc.hardware | 590 | 392 | 0.649 | 0.666 | 0.657 |
| 5 | comp.sys.mac.hardware | 578 | 385 | 0.734 | 0.694 | 0.713 |
| 6 | comp.windows.x | 593 | 395 | 0.813 | 0.704 | 0.754 |
| 7 | misc.forsale | 585 | 390 | 0.778 | 0.792 | 0.785 |
| 8 | rec.autos | 594 | 396 | 0.749 | 0.702 | 0.725 |
| 9 | rec.motorcycles | 598 | 398 | 0.793 | 0.749 | 0.770 |
| 10 | rec.sport.baseball | 597 | 397 | 0.852 | 0.798 | 0.824 |
| 11 | rec.sport.hockey | 600 | 399 | 0.912 | 0.855 | 0.882 |
| 12 | sci.crypt | 595 | 396 | 0.843 | 0.730 | 0.782 |
| 13 | sci.electronics | 591 | 393 | 0.628 | 0.611 | 0.619 |
| 14 | sci.med | 594 | 396 | 0.798 | 0.768 | 0.782 |
| 15 | sci.space | 593 | 394 | 0.739 | 0.726 | 0.732 |
| 16 | soc.religion.christian | 599 | 398 | 0.637 | 0.819 | 0.716 |
| 17 | talk.politics.guns | 546 | 364 | 0.593 | 0.695 | 0.640 |
| 18 | talk.politics.mideast | 564 | 376 | 0.835 | 0.755 | 0.793 |
| 19 | talk.politics.misc | 465 | 310 | 0.565 | 0.465 | 0.510 |
| 20 | talk.religion.misc | 377 | 251 | 0.485 | 0.315 | 0.382 |

We independently checked the ordered predictions, retained test IDs and both confusion matrices for each model against a scikit-learn 1.8.0 run. [Verification hashes](../../text-crosscheck.json) · [Fitting and scoring rules](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#text-classification).

Run `make reproduce ID=news` to check the split hashes and scores against this macos-aarch64 run. [Methods and limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#rust-baselines) · [Full diagnostics](stats.json).

**Next comparison:** Strip headers, footers and quotations one at a time. Use the same posts and classifier settings to isolate the effect of each rule.

## 📦 Access and preparation


[20 Newsgroups · Jason Rennie, MIT CSAIL · terms and attribution](https://scikit-learn.org/stable/datasets/real_world.html#the-20-newsgroups-text-dataset) · 14.46 MB before extraction. Revision: `20news-bydate`.

From the repository root with Rust and Make:

```sh
make plan ID=news
make download ID=news
make verify ID=news
make inventory ID=news
make prepare ID=news
make reproduce ID=news
```

Cache directory: `data/raw/news/20news-bydate/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [20news-bydate.tar.gz](https://people.csail.mit.edu/jrennie/20Newsgroups/20news-bydate.tar.gz) · 14464277 bytes · SHA-256 `8f1b2514ca22a5ade8fbb9cfa5727df95fa587f4c87b786e15c759fa66d95610`

**Integrity check:** The MIT archive matches the SHA-256 in scikit-learn 1.8.0 for the by-date edition. [Verification source](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_twenty_newsgroups.py#L59-L64).

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/news/20news-bydate/`. `make profile ID=news` computes statistics without exporting data.

Use a CSV reader that preserves multiline UTF-8 fields. The columns are `text,target`, with the target dictionary in `labels.json`. Only cleaned text is exported. Preserve empty strings instead of interpreting them as missing values.



## 📚 Sources and related work

- [scikit-learn 1.8 · classification of text documents using sparse features](https://scikit-learn.org/1.8/auto_examples/text/plot_document_classification_20newsgroups.html)
- [Statistics and edition reference · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_20newsgroups.html)
- [Related resource · doi.org](https://doi.org/10.1016/B978-1-55860-377-6.50048-7)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
