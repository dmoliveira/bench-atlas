# 20 Newsgroups

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/news/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Assign Usenet messages to one of twenty discussion topics. Some groups have closely related vocabularies, such as computer hardware and operating systems.

**Steward & edition:** 20 Newsgroups corpus · Ken Lang, with the 20news-bydate edition distributed by scikit-learn · [Original source](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Media · Text |
| Scale | 18.8k documents |
| Structure | 18,846 documents, 20 topics |
| Split | 11,314 train / 7,532 test |
| Primary metric | Macro-F1 ↑ · higher is better |
| Source evidence | Reported • host blocked |

Vocabulary size depends on tokenisation. Fit TF-IDF on training only. The download returned HTTP 403 here.

## 🔬 How to evaluate

Use official split and strip headers, footers and quotes.

Use the date-based split. Header fields, signatures and repeated quotations can name the group or author directly. Fit the vocabulary and inverse document frequencies on cleaned training posts. Inspect per-topic F1.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** TF-IDF + linear SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**scikit-learn download** · Unverified. Review the [provider's access conditions](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html) before following this recipe.

```sh
python -c "from sklearn.datasets import fetch_20newsgroups as f; print([len(f(subset=s, data_home='data/news', remove=('headers','footers','quotes')).data) for s in ('train','test')])"
```

## 📚 Sources and related work

- [scikit-learn · classification of text documents using sparse features](https://scikit-learn.org/stable/auto_examples/text/plot_document_classification_20newsgroups.html)
- [Statistics and edition reference · scikit-learn.org](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_20newsgroups.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
