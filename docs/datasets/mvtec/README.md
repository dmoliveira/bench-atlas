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
| Source evidence | Published |

Use original AD, not AD 2. Start with bottle. Review non-commercial terms before use.

## 🔬 How to evaluate

Fit on normal training images only. Report pixel AUROC separately.

Fit representations and any memory bank on normal training images. Keep test defect masks out of threshold selection. Evaluate categories separately and state the averaging rule. The provider restricts commercial use.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** PatchCore. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Provider page** · Multi-GB, inspect publisher. Review the [provider's access conditions](https://www.mvtec.com/research-teaching/datasets/mvtec-ad) before following this recipe.

```text
Choose original MVTec AD and download the category or complete archive to data/mvtec/. Keep train, test and ground_truth directories.
```

## 📚 Sources and related work

- [Bergmann et al. · MVTec AD: A Comprehensive Real-World Dataset for Unsupervised Anomaly Detection](https://www.mvtec.com/research-teaching/datasets/mvtec-ad)
- [Related resource · openaccess.thecvf.com](https://openaccess.thecvf.com/content_CVPR_2019/papers/Bergmann_MVTec_AD_--_A_Comprehensive_Real-World_Dataset_for_Unsupervised_Anomaly_CVPR_2019_paper.pdf)
- [Related resource · github.com](https://github.com/amazon-science/patchcore-inspection)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
