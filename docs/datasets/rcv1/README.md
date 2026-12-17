<img align="right" width="88" alt="" src="symbol.webp">

# RCV1-v2

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/rcv1/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Assign multiple topical labels to newswire documents. Sparse term weights and sparse binary topic memberships have very different dimensions.

**Steward & edition:** Reuters and the RCV1-v2 research team · scikit-learn distribution · [Original source](https://scikit-learn.org/stable/modules/generated/sklearn.datasets.fetch_rcv1.html)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | News · Multi-label |
| Scale | 804,414 docs |
| Structure | 47,236 sparse predictors, 103 topics |
| Split | 23,149 train / 781,265 test |
| Primary metric | Micro-F1 ↑ · higher is better |
| Source evidence | File manifest checked |

One document may have multiple labels. Add macro-F1 for rare topics.

## 🔬 How to evaluate

Tune thresholds on training folds. Never densify.

Preserve the chronological LYRL2004 split and sparse representation. Optimise thresholds on training folds, then report micro-F1 over all decisions and macro-F1 over topics. Document whether hierarchy constraints are applied.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** One-vs-rest SGD. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Reuters RCV1-v2 · scikit-learn Figshare mirror · terms and attribution](https://jmlr.org/papers/v5/lewis04a.html) · 655.07 MB before extraction. Revision: `rcv1-v2-lyrl2004`.

From the repository root with Rust and Make:

```sh
make plan ID=rcv1
make download ID=rcv1 MAX_MIB=625
make verify ID=rcv1
```

Cache directory: `data/raw/rcv1/rcv1-v2-lyrl2004/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [lyrl2004_vectors_test_pt0.dat.gz](https://ndownloader.figshare.com/files/5976069) · 159714548 bytes · SHA-256 `ed40f7e418d10484091b059703eeb95ae3199fe042891dcec4be6696b9968374`
- [lyrl2004_vectors_test_pt1.dat.gz](https://ndownloader.figshare.com/files/5976066) · 161711007 bytes · SHA-256 `87700668ae45d45d5ca1ef6ae9bd81ab0f5ec88cc95dcef9ae7838f727a13aa6`
- [lyrl2004_vectors_test_pt2.dat.gz](https://ndownloader.figshare.com/files/5976063) · 158418861 bytes · SHA-256 `48143ac703cbe33299f7ae9f4995db49a258690f60e5debbff8995c34841c7f5`
- [lyrl2004_vectors_test_pt3.dat.gz](https://ndownloader.figshare.com/files/5976060) · 149356640 bytes · SHA-256 `dfcb0d658311481523c6e6ca0c3f5a3e1d3d12cde5d7a8ce629a9006ec7dbb39`
- [lyrl2004_vectors_train.dat.gz](https://ndownloader.figshare.com/files/5976057) · 18594396 bytes · SHA-256 `5468f656d0ba7a83afc7ad44841cf9a53048a5c083eedc005dcdb5cc768924ae`
- [rcv1v2.topics.qrels.gz](https://ndownloader.figshare.com/files/5976048) · 7272130 bytes · SHA-256 `2a98e5e5d8b770bded93afc8930d88299474317fe14181aee1466cc754d0d1c1`

**Integrity check:** All six Figshare IDs and compressed-file SHA-256 values follow scikit-learn 1.8.0. Merge by document ID, preserving the LYRL2004 split. [Verification source](https://github.com/scikit-learn/scikit-learn/blob/1.8.0/sklearn/datasets/_rcv1.py).



## 📚 Sources and related work

- [Lewis et al. · RCV1: A New Benchmark Collection for Text Categorization Research](https://www.jmlr.org/papers/volume5/lewis04a/lewis04a.pdf)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
