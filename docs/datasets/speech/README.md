<img align="right" width="88" alt="" src="symbol.webp">

# Speech Commands

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/speech/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Recognise short spoken keywords in one-second audio clips. The selected TFDS task includes silence and unknown categories alongside ten commands.

**Steward & edition:** Pete Warden and contributors · TensorFlow Datasets edition · [Original source](https://www.tensorflow.org/datasets/catalog/speech_commands)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Audio · Keyword spotting |
| Scale | 100,503 TFDS examples |
| Structure | 12 TFDS labels including silence and unknown |
| Split | 85,511 train / 10,102 validation / 4,890 test |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Published |

This adapter differs from the original 35-word archive. Keep their scores separate.

## 🔬 How to evaluate

Use the TensorFlow Datasets split and its label mapping.

Keep speaker partitions and the TFDS class mapping. Generate augmented variants only after splitting. For streaming deployment add false activations per hour and detection latency to isolated-clip accuracy.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Log-mel + CNN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Optional Python package** · 2.37 GiB transfer, 8.17 GiB prepared. Review the [provider's access conditions](https://www.tensorflow.org/datasets/catalog/speech_commands) before following this recipe.

```sh
python -m pip install tensorflow tensorflow-datasets && python -c "import tensorflow_datasets as t; print(t.load('speech_commands',data_dir='data/speech',with_info=True)[1].splits)"
```

## 📚 Sources and related work

- [Warden · Speech Commands: A Dataset for Limited-Vocabulary Speech Recognition](https://arxiv.org/abs/1804.03209)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
