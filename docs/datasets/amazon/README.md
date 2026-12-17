<img align="right" width="88" alt="" src="symbol.webp">

# Amazon Reviews 2023

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/amazon/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Study product recommendation using reviews, ratings and item metadata. All_Beauty is the starter category from the 2023 release. Its size and population differ from the full corpus.

**Steward & edition:** McAuley Lab · University of California San Diego · [Original source](https://amazon-reviews-2023.github.io/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Commerce · Recommendation |
| Scale | 571M+ reviews |
| Structure | 571.54M reviews across 33 categories |
| Split | Choose temporal splits by category |
| Primary metric | NDCG@10 ↑ · higher is better |
| Source evidence | Measured |

Full release spans May 1996 to September 2023. The selected All_Beauty subset has 701,528 JSON lines.

## 🔬 How to evaluate

Start with one category and freeze time cut-offs and candidate sets.

Specify whether items are individual ASINs or parent products. Freeze the candidate universe at each cutoff. Report cold-start users, repeat purchases and negative sampling rules with ranking results.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Popularity, item similarity. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[McAuley Lab · UC San Diego · terms and attribution](https://amazon-reviews-2023.github.io/) · 94.44 MB before extraction. Revision: `amazon-2023-all-beauty`.

From the repository root with Rust and Make:

```sh
make plan ID=amazon
make download ID=amazon
make verify ID=amazon
```

Cache directory: `data/raw/amazon/amazon-2023-all-beauty/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [All_Beauty.jsonl.gz](https://mcauleylab.ucsd.edu/public_datasets/data/amazon_2023/raw/review_categories/All_Beauty.jsonl.gz) · 94441517 bytes · SHA-256 `ee00e66835567c3f12fde6a482f8d7055c22cac2d0924f677263affdd8a0e349`



## 📚 Sources and related work

- [Hou et al. · Bridging Language and Items for Retrieval and Recommendation](https://arxiv.org/abs/2403.03952)
- [Related resource · huggingface.co](https://huggingface.co/datasets/McAuley-Lab/Amazon-Reviews-2023)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
