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
| Source evidence | File manifest checked |

Start with val2017 and matching instances annotations. Use train2017 for training. Respect individual image rights.

## 🔬 How to evaluate

Use COCOeval for bounding boxes and masks separately.

Check image IDs and category mappings against the matching 2017 annotations. Use the COCO evaluator to average precision over IoU thresholds 0.50 to 0.95. Declare the split, image resolution and pretraining data. Image rights vary by source.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Faster R-CNN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[COCO Consortium · 2017 detection · terms and attribution](https://cocodataset.org/#termsofuse) · 20.41 GB before extraction. Revision: `coco-2017-trainval`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 6.53 MB

Only instances_val2017.json: 36,781 annotations for 5,000 validation images and 80 categories. No images or training annotations.

```sh
make sample ID=coco
make verify-sample ID=coco
```

Sample directory: `data/samples/coco/coco-2017-trainval/validation-instances/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 20.41 GB

From the repository root with Rust and Make:

```sh
make plan ID=coco
make download ID=coco MAX_MIB=19461
make verify ID=coco
```

Cache directory: `data/raw/coco/coco-2017-trainval/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [annotations_trainval2017.zip](https://s3.amazonaws.com/images.cocodataset.org/annotations/annotations_trainval2017.zip) · 252907541 bytes · SHA-256 `113a836d90195ee1f884e704da6304dfaaecff1f023f49b6ca93c4aaae470268`
- [train2017.zip](https://s3.amazonaws.com/images.cocodataset.org/zips/train2017.zip) · 19336861798 bytes · SHA-256 `69a8bb58ea5f8f99d24875f21416de2e9ded3178e903f1f7603e283b9e06d929`
- [val2017.zip](https://s3.amazonaws.com/images.cocodataset.org/zips/val2017.zip) · 815585330 bytes · SHA-256 `4f7e2ccb2866ec5041993c9cf2a952bbed69647b115d0f74da7ce8f4bef82f05`

**Integrity check:** These three original COCO archives use the HTTPS S3 endpoint. Lengths and SHA-256 pins come from TensorFlow Datasets. [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/url_checksums/coco.txt).



## 📚 Sources and related work

- [Lin et al. · Microsoft COCO: Common Objects in Context](https://arxiv.org/abs/1405.0312)
- [Related resource · github.com](https://github.com/cocodataset/cocoapi)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
