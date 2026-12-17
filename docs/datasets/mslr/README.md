<img align="right" width="88" alt="" src="symbol.webp">

# MSLR-WEB10K

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/mslr/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Rank URLs for a search query using relevance grades and engineered query-document features. WEB10K is the smaller release from the MSLR family.

**Steward & edition:** Microsoft Research · [Original source](https://www.microsoft.com/en-us/research/project/mslr/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Search · Ranking |
| Scale | 10k queries |
| Structure | 136 features per query–URL pair |
| Split | Five folds with train / validation / test |
| Primary metric | NDCG@10 ↑ · higher is better |
| Source evidence | Published |

1,200,192 pairs, 10,000 queries, grades 0 to 4. Do not concatenate folds.

## 🔬 How to evaluate

Use provided folds and keep each query intact.

Parse the qid field separately from the 136 features. Score each query at depth ten, document treatment of queries with zero ideal gain and average across queries. Repeat on the supplied folds.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** LambdaMART. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Microsoft • licensed download** · ≈1.2 GB. Review the [Microsoft agreement and file list](https://www.microsoft.com/en-us/research/project/mslr/). Once authorised, set `MSLR_WEB10K_URL` locally to a direct OneDrive download link or save the original ZIP to `data/mslr/MSLR-WEB10K.zip`.

```sh
make access GROUP=mslr
make download ID=mslr MAX_MIB=1536
make verify ID=mslr
```

The downloader checks Microsoft's MD5 `97c5d4e7c171e475c91d7031e4fd8e79`, validates the archive members and records a local SHA-256 in `data/raw/mslr/web10k/`.

## 📚 Sources and related work

- [LightGBM · LambdaRank example](https://github.com/microsoft/LightGBM/tree/master/examples/lambdarank)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
