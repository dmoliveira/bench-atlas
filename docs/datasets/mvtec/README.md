<img align="right" width="88" alt="" src="symbol.webp">

# MVTec AD

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/mvtec/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Localise defects in industrial objects and textures using examples of normal appearance. Image labels and pixel masks support distinct evaluation tasks.

**Steward & edition:** MVTec Software GmbH · original MVTec AD · [Original source](https://www.mvtec.com/research-teaching/datasets/mvtec-ad)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Manufacturing · Anomaly localisation |
| Scale | 5,354 images |
| Structure | 15 categories with defect masks |
| Split | 3,629 train / 1,725 test |
| Primary metric | Image AUROC ↑ · higher is better |
| Source evidence | File manifest checked |

Use original AD, not AD 2. Start with bottle. Review non-commercial terms before use.

## 🔬 How to evaluate

Fit on normal training images only. Report pixel AUROC separately.

Fit representations and any memory bank on normal training images. Keep test defect masks out of threshold selection. Evaluate categories separately and state the averaging rule. The provider restricts commercial use.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** PatchCore. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[MVTec Software · original AD · terms and attribution](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) · 5.26 GB before extraction. Revision: `mvtec-ad-original`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 2.10 MB

One broken_large test image (000.png), its segmentation mask, readme and licence. For non-commercial reader checks only; exclude this test image from training.

```sh
make sample ID=mvtec
make verify-sample ID=mvtec
```

Sample directory: `data/samples/mvtec/mvtec-ad-original/bottle-pair/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 5.26 GB

From the repository root with Rust and Make:

```sh
make plan ID=mvtec
make download ID=mvtec MAX_MIB=5022
make verify ID=mvtec
```

Cache directory: `data/raw/mvtec/mvtec-ad-original/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [mvtec_anomaly_detection.tar.xz](https://mvtec-datasets.com/datasets/mvtec_anomaly_detection/mvtec_anomaly_detection.tar.xz) · 5264982680 bytes · SHA-256 `cf4313b13603bec67abb49ca959488f7eedce2a9f7795ec54446c649ac98cd3d`

**Integrity check:** Anomalib records the publisher's tar.xz URL and SHA-256 for the original AD release. Review the non-commercial CC BY-NC-SA 4.0 terms. [Verification source](https://github.com/open-edge-platform/anomalib/blob/88bf561abde42e6302b2fb31237456f640744688/src/anomalib/data/datamodules/image/mvtecad.py).



## 📚 Sources and related work

- [Bergmann et al. · MVTec AD: A Comprehensive Real-World Dataset for Unsupervised Anomaly Detection](https://www.mvtec.com/research-teaching/datasets/mvtec-ad)
- [Related resource · openaccess.thecvf.com](https://openaccess.thecvf.com/content_CVPR_2019/papers/Bergmann_MVTec_AD_--_A_Comprehensive_Real-World_Dataset_for_Unsupervised_Anomaly_CVPR_2019_paper.pdf)
- [Related resource · github.com](https://github.com/amazon-science/patchcore-inspection)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
