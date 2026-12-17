<img align="right" width="88" alt="" src="symbol.webp">

# ECG5000

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/ecg/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Classify segmented cardiac beats by waveform. The archive contains a single long recording divided into beats and normalised to a common length.

**Steward & edition:** UCR and UEA time series archive · ECG5000 · [Original source](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Health · Signals |
| Scale | 5,000 beats |
| Structure | 140 time steps per beat |
| Split | 500 train / 4,500 test |
| Primary metric | Macro-F1 ↑ · higher is better |
| Source evidence | Measured |

Five classes. Each TXT row starts with the label. The archive has multiple formats of the same beats.

## 🔬 How to evaluate

Preserve supplied split and report per-class recall.

Do not concatenate the TXT, ARFF and other encodings of the same observations. Tune distance and warping-window choices on training beats only. The provided split does not establish generalisation across patients.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** 1-NN with DTW. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Time Series Classification Archive · terms and attribution](https://www.timeseriesclassification.com/description.php?Dataset=ECG5000) · 10.61 MB before extraction. Revision: `ecg5000`.

From the repository root with Rust and Make:

```sh
make plan ID=ecg
make download ID=ecg
make verify ID=ecg
```

Cache directory: `data/raw/ecg/ecg5000/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [ECG5000.zip](https://www.timeseriesclassification.com/aeon-toolkit/ECG5000.zip) · 10614407 bytes · SHA-256 `41f6de20ac895e9ce31753860995518951f1ed42a405d0e51c909d27e3b3c5a4`



## 📚 Sources and related work

- [Dau et al. · The UCR Time Series Archive](https://arxiv.org/abs/1810.07758)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
