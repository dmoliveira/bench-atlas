<img align="right" width="88" alt="" src="symbol.webp">

# COCO 2017

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/coco/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Locate objects and segment individual instances in everyday photographs. The object detection and instance segmentation tasks use related annotations but different overlap calculations.

**Steward & edition:** COCO Consortium · 2017 release · [Original source](https://cocodataset.org/#download)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Vision · Detection |
| Scale | 118,287 train |
| Structure | 80 object categories |
| Split | 118,287 train / 5,000 validation |
| Primary metric | COCO AP ↑ · higher is better |
| Source evidence | Published |

Start with val2017 and matching instances annotations. Use train2017 for training. Respect individual image rights.

## 🔬 How to evaluate

Use COCOeval for bounding boxes and masks separately.

Check image IDs and category mappings against the matching 2017 annotations. Use the COCO evaluator to average precision over IoU thresholds 0.50 to 0.95. Declare the split, image resolution and pretraining data. Image rights vary by source.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Faster R-CNN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Provider page** · ~18 GB train + ~1 GB validation plus annotations. Review the [provider's access conditions](https://cocodataset.org/#download) before following this recipe.

```text
Select 2017 Train images, 2017 Val images and 2017 Train/Val annotations. Save under data/coco/. Verify image IDs against instances_val2017.json.
```

## 📚 Sources and related work

- [Lin et al. · Microsoft COCO: Common Objects in Context](https://arxiv.org/abs/1405.0312)
- [Related resource · github.com](https://github.com/cocodataset/cocoapi)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
