<img align="right" width="88" alt="" src="symbol.webp">

# ESC-50

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/esc/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify environmental sounds such as rain, engines and animal calls from five-second excerpts. The clips are drawn from longer source recordings.

**Steward & edition:** Karol J. Piczak · Freesound contributors · [Original source](https://github.com/karolpiczak/ESC-50)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Audio · Sound classification |
| Scale | 2,000 clips |
| Structure | 50 classes, 40 examples each |
| Split | 5 folds of 400 clips |
| Primary metric | Accuracy ↑ · higher is better |
| Source evidence | Measured |

The archive contains 2,000 five-second WAV clips. Check non-commercial terms and source licences.

## 🔬 How to evaluate

Use five supplied folds to avoid source recording overlap.

Respect the provided folds, which group clips from the same source recording. Report the mean and spread over all five folds. Review the licence of each original recording and the ESC-50 collection before sharing clips.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Log-mel + linear SVM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Karol J. Piczak · ESC-50 · terms and attribution](https://github.com/karolpiczak/ESC-50#license) · 645.83 MB before extraction. Revision: `esc-50-33c8ce9`.

From the repository root with Rust and Make:

```sh
make plan ID=esc
make download ID=esc MAX_MIB=616
make verify ID=esc
```

Cache directory: `data/raw/esc/esc-50-33c8ce9/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [esc-50.zip](https://codeload.github.com/karolpiczak/ESC-50/zip/33c8ce9eb2cf0b1c2f8bcf322eb349b6be34dbb6) · 645832161 bytes · SHA-256 `661183a6f53ef04f12c9bd618fed0ddc1713280d6c94a5a5431e844ba6f6a21f`

**Integrity check:** The commit archive passed ZIP integrity checks and contained 2,000 WAV files under audio/. Check the non-commercial licence and per-clip attribution. [Verification source](https://github.com/karolpiczak/ESC-50/tree/33c8ce9eb2cf0b1c2f8bcf322eb349b6be34dbb6).



## 📚 Sources and related work

- [Piczak · ESC: Dataset for Environmental Sound Classification](https://doi.org/10.1145/2733373.2806390)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
