<img align="right" width="88" alt="" src="symbol.webp">

# California Housing

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/housing/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate the median house value of a California census block group using 1990 census attributes and proximity to the ocean. The observation is a neighbourhood, not an individual sale.

**Steward & edition:** R. Kelley Pace and Ronald Barry · CSV edition by Aurélien Géron · [Original source](https://github.com/ageron/handson-ml2/tree/master/datasets/housing)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Property · Regression |
| Scale | 20,640 |
| Structure | 9 features including ocean proximity |
| Split | 16,512 train / 4,128 test |
| Primary metric | RMSE ↓ · lower is better |
| Missing cells | 207 |
| Repeated rows | 0 |
| Source evidence | Measured |

Target mean US$206,855.82. Range US$14,999 to US$500,001. Missing bedrooms in 207 rows.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**random 80/20 · seed 42.** Response: USD.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 16512 | 4128 |
| Target mean | 207194.694 | 205500.310 |
| Population standard deviation | 115619.125 | 114473.096 |
| Target range | 14999.000 – 500001.000 | 14999.000 – 500001.000 |
| CSV bytes | 1139811 | 283830 |

**Split checks:** 0 shared source row IDs · 0 test rows with an identical training row after projection. [Compared 206400 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Random split. Géron edition with ocean proximity and missing bedrooms. Predict US dollars.

Fit bedroom imputation and category encoding on training rows. The upper price cap compresses errors in expensive areas. For a spatial transfer study, hold out geographic blocks and label that as a separate protocol.

### Reference results

| Run | Model | Training | Test | RMSE |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 16512 | 4128 | 54986.045387 |
| macOS arm64 | Extra Trees | 16512 | 4128 | 54986.045387 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Random 80/20 holdout with seed 42.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Extra Trees. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Aurélien Géron · Hands-On Machine Learning · terms and attribution](https://github.com/ageron/handson-ml2/tree/master/datasets/housing) · 1.42 MB before extraction. Revision: `handson-ml2`.

From the repository root with Rust and Make:

```sh
make plan ID=housing
make download ID=housing
make verify ID=housing
make prepare ID=housing
```

Cache directory: `data/raw/housing/handson-ml2/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [housing.csv](https://raw.githubusercontent.com/ageron/handson-ml2/master/datasets/housing/housing.csv) · 1423529 bytes · SHA-256 `8a3727f4cf54ac1a327f69b1d5b4db54c5834ea81c6e4efc0d163300022a685e`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/housing/handson-ml2/`. `make profile ID=housing` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=housing
make parity ID=housing
make compare GROUP=housing
```

The labelled CSV splits and score are written to `out/housing/`.


## 📚 Sources and related work

- [Hands-On Machine Learning · end-to-end housing project](https://github.com/ageron/handson-ml2/blob/master/02_end_to_end_machine_learning_project.ipynb)
- [Related resource · github.com](https://github.com/ageron/handson-ml2)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
