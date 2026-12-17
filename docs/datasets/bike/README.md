<img align="right" width="88" alt="" src="symbol.webp">

# Bike Sharing

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/bike/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Forecast hourly bicycle hires in Washington, D.C. during 2011–2012. The release contains day and hour summaries; use hour.csv for this workload.

**Steward & edition:** Hadi Fanaee-T · Capital Bikeshare data, UCI Machine Learning Repository · [Original source](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Transport · Forecasting |
| Scale | 17,379 hours |
| Structure | 7 calendar features |
| Split | 13,903 train / 3,476 test |
| Primary metric | MAE ↓ · lower is better |
| Missing cells | 0 |
| Repeated rows | 541 |
| Source evidence | Measured |

Mean 189.46 hires per hour. Range 1 to 977. Fifteen test rows match training after calendar projection.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**chronological 80/20 · stable order, boundary ties in test.** Response: rentals per hour.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 13903 | 3476 |
| Time window | 2011-01-01 00:00 – 2012-08-07 11:00 | 2012-08-07 12:00 – 2012-12-31 23:00 |
| Target mean | 174.639 | 248.755 |
| Population standard deviation | 166.949 | 220.485 |
| Target range | 1.000 – 957.000 | 1.000 – 977.000 |
| CSV bytes | 253219 | 65440 |

**Split checks:** 0 shared source row IDs · 15 test rows with an identical training row after projection. [Compared 139032 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Time order. Calendar features only. Exclude realised weather and component counts.

Reserve the latest observations by instant. The target equals casual plus registered, so those counts reveal the answer. Realised weather would also change the prediction scenario. For rolling validation, use past-only folds and account for missing hours before adding lags.

### Reference results

| Run | Model | Training | Test | MAE |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 13903 | 3476 | 71.675632 |
| macOS arm64 | Extra Trees | 13903 | 3476 | 71.675632 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Chronological holdout, first 80% for training subject to the ordering constraints above.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Seasonal naive, histogram boosting. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset) · 280.0 kB before extraction. Revision: `hour-2011-2012`.

From the repository root with Rust and Make:

```sh
make plan ID=bike
make download ID=bike
make verify ID=bike
make prepare ID=bike
```

Cache directory: `data/raw/bike/hour-2011-2012/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [bike.zip](https://archive.ics.uci.edu/static/public/275/bike+sharing+dataset.zip) · 279992 bytes · SHA-256 `b70182d0d0508e9abbb79306ce5c0cec34869000f8220175ac83d11dbe845401`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/bike/hour-2011-2012/`. `make profile ID=bike` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=bike
make parity ID=bike
make compare GROUP=bike
```

The labelled CSV splits and score are written to `out/bike/`.


## 📚 Sources and related work

- [scikit-learn · lagged features for time series forecasting](https://scikit-learn.org/stable/auto_examples/applications/plot_time_series_lagged_features.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
