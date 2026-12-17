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
| Source evidence | File manifest checked |

The two raw archives need the TFDS transformation to produce the reported 12-label task. Keep its scores separate from those for the 35-word task.

## 🔬 How to evaluate

Use the TensorFlow Datasets split and its label mapping.

Keep speaker partitions and the TFDS class mapping. Generate augmented variants only after splitting. For streaming deployment add false activations per hour and detection latency to isolated-clip accuracy.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Log-mel + CNN. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[TensorFlow · Speech Commands v0.02 · terms and attribution](https://www.tensorflow.org/datasets/catalog/speech_commands) · 2.54 GB before extraction. Revision: `speech-commands-v0.02`.

**Registry pin:** the provider endpoint was checked against published file metadata. The entire release has not been verified locally by Bench Atlas. `make verify` checks every byte after download.

### Small download · 112.56 MB

The original v0.02 test archive only. Use it to check audio decoding. Keep held-out examples out of fitting and tuning.

```sh
make sample ID=speech
make verify-sample ID=speech
```

Sample directory: `data/samples/speech/speech-commands-v0.02/test-archive/`. This check covers only the named sample. [Sample pins and method](metadata.json) · [How verification works](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md#small-downloads).

### Full edition · 2.54 GB

From the repository root with Rust and Make:

```sh
make plan ID=speech
make download ID=speech MAX_MIB=2424
make verify ID=speech
```

Cache directory: `data/raw/speech/speech-commands-v0.02/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [speech_commands_test_set_v0.02.tar.gz](https://storage.googleapis.com/download.tensorflow.org/data/speech_commands_test_set_v0.02.tar.gz) · 112563277 bytes · SHA-256 `cc2a00c1147c2254e9be3fa0f779d8c17421dc349b86366567a8edfa9acd51df`
- [speech_commands_v0.02.tar.gz](https://storage.googleapis.com/download.tensorflow.org/data/speech_commands_v0.02.tar.gz) · 2428923189 bytes · SHA-256 `af14739ee7dc311471de98f5f9d2c9191b18aedfe957f4a6ff791c709868ff58`

**Integrity check:** Both compressed archives are pinned to TensorFlow Datasets. The TFDS 12-label transformation is a separate preparation step. [Verification source](https://github.com/tensorflow/datasets/blob/252301af4a62f264bddf16491fd0bfe57db8140f/tensorflow_datasets/datasets/speech_commands/checksums.tsv).



## 📚 Sources and related work

- [Warden · Speech Commands: A Dataset for Limited-Vocabulary Speech Recognition](https://arxiv.org/abs/1804.03209)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
