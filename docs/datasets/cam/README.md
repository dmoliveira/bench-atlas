<img align="right" width="88" alt="" src="symbol.webp">

# Camelyon17

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/cam/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Identify lymph node image patches containing tumour tissue across hospitals. Scanner and staining differences provide a test of distribution shift.

**Steward & edition:** WILDS team · CAMELYON17 challenge data · [Original source](https://wilds.stanford.edu/leaderboard/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Vision |
| Scale | 455k+ patches |
| Structure | 455,954 patches of 96 × 96 pixels |
| Split | 302,436 train / 33,560 ID validation / 34,904 OOD validation / 85,054 test |
| Primary metric | OOD accuracy ↑ · higher is better |
| Source evidence | File manifest checked |

Five hospitals. Report out-of-distribution test accuracy separately from in-distribution validation.

## 🔬 How to evaluate

Evaluate on held-out hospitals. Declare pretraining.

Keep hospital and slide groupings intact. Tune on the designated validation domains. WILDS reports 82.0% test accuracy for an augmented DenseNet121 and 96.5% for a pretrained CLIP ViT-L; training resources differ.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** DenseNet121. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[WILDS · Camelyon17 · terms and attribution](https://huggingface.co/datasets/pangwei/wilds-camelyon17) · 10.66 GB before extraction. Revision: `wilds-labeled-v1.0`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 4.19 MB

The complete metadata.csv for 455,954 labelled patches. Inspect split assignments and hospital groups without fetching the images.

```sh
make sample ID=cam
make verify-sample ID=cam
```

Sample directory: `data/samples/cam/wilds-labeled-v1.0/patch-metadata/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 10.66 GB

From the repository root with Rust and Make:

```sh
make plan ID=cam
make download ID=cam MAX_MIB=10166
make verify ID=cam
```

Cache directory: `data/raw/cam/wilds-labeled-v1.0/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [camelyon17_v1.0.tar.gz](https://huggingface.co/datasets/pangwei/wilds-camelyon17/resolve/2ed40cf44d4e63de0e89f756e5ef95108127c1df/camelyon17_v1.0.tar.gz) · 10658894493 bytes · SHA-256 `9895fa1f425cf4bc3454ca48dc18bd0a861c893d22df2b80cbd0d0e6d9cfe0b0`

**Integrity check:** The WILDS data loader, checksum file and Hugging Face metadata identify this labelled archive. The separate unlabelled release is excluded. [Verification source](https://huggingface.co/datasets/pangwei/wilds-camelyon17/blob/2ed40cf44d4e63de0e89f756e5ef95108127c1df/SHA256SUMS).



## 📚 Sources and related work

- [WILDS · official out-of-distribution leaderboard](https://wilds.stanford.edu/leaderboard/)
- [Statistics and edition reference · github.com](https://github.com/p-lambda/wilds/blob/main/wilds/datasets/camelyon17_dataset.py)
- [Related resource · arxiv.org](https://arxiv.org/abs/2012.07421)
- [Related resource · github.com](https://github.com/p-lambda/wilds)
- [Related resource · huggingface.co](https://huggingface.co/datasets/pangwei/wilds-camelyon17)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
