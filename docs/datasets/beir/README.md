<img align="right" width="88" alt="" src="symbol.webp">

# BEIR / SciFact

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/beir/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Retrieve scientific abstracts relevant to a claim. The target is a ranked list of supporting or contradicting evidence, not a verdict about the claim itself.

**Steward & edition:** Allen Institute for AI · SciFact as packaged by BEIR · [Original source](https://github.com/beir-cellar/beir)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Search · Retrieval |
| Scale | 5,183 documents |
| Structure | 1,109 queries in total |
| Split | 809 train / 300 test queries |
| Primary metric | NDCG@10 ↑ · higher is better |
| Source evidence | Measured |

SciFact starter subset only. Rank against all abstracts. Do not report as an aggregate BEIR score.

## 🔬 How to evaluate

Use matching query IDs from qrels. Keep zero-shot and fine-tuned tracks separate.

Keep document identifiers as strings and evaluate the test qrels against the full corpus. Establish a BM25 baseline with documented tokenisation. A system fine-tuned on SciFact is not zero-shot on SciFact.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** BM25, dense retrieval. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[BEIR · UKP Lab, TU Darmstadt · terms and attribution](https://github.com/beir-cellar/beir) · 2.82 MB before extraction. Revision: `scifact`.

From the repository root with Rust and Make:

```sh
make plan ID=beir
make download ID=beir
make verify ID=beir
```

Cache directory: `data/raw/beir/scifact/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [scifact.zip](https://public.ukp.informatik.tu-darmstadt.de/thakur/BEIR/datasets/scifact.zip) · 2816079 bytes · SHA-256 `536e14446a0ba56ed1398ab1055f39fe852686ecad24a6306c80c490fa8e0165`



## 📚 Sources and related work

- [Thakur et al. · BEIR: A Heterogeneous Benchmark for Zero-shot Evaluation of Information Retrieval Models](https://arxiv.org/abs/2104.08663)
- [Related resource · arxiv.org](https://arxiv.org/abs/2004.14974)
- [Related resource · huggingface.co](https://huggingface.co/datasets/BeIR/scifact)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
