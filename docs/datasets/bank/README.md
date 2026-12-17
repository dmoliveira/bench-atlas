<img align="right" width="88" alt="" src="symbol.webp">

# Bank Marketing

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/bank/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether a Portuguese bank customer will subscribe to a term deposit. This task uses the older bank-full.csv in the inner bank.zip, not the smaller sample or the bank-additional edition.

**Steward & edition:** Sérgio Moro, Paulo Cortez and Paulo Rita · UCI Machine Learning Repository · [Original source](https://archive.ics.uci.edu/dataset/222/bank+marketing)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Banking · Classification |
| Scale | 45,211 |
| Structure | 15 features after removing duration |
| Split | 36,168 train / 9,043 test |
| Primary metric | AP ↑ · higher is better |
| Missing cells | 0 |
| Repeated rows | 16 |
| Source evidence | Measured |

5,289 subscriptions (11.70%). Five exact test matches in training. The string unknown is a category.

Missing cells and repeats are measured on prepared rows including the target, before imputation. Identical projected rows need not identify the same event.

### Measured train and test partitions

**stratified 80/20 · seed 42.** Response: subscription = 1.

| Statistic | Training | Test |
|---|---:|---:|
| Observations | 36168 | 9043 |
| Positive cases | 4231 | 1058 |
| Positive rate | 11.698% | 11.700% |
| CSV bytes | 2787684 | 697178 |

**Split checks:** 0 shared source row IDs · 5 test rows with an identical training row after projection. [Compared 723376 ordered cells against the Mac reference](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md#native-split-audit). [Statistics and split fingerprints](stats.json).

## 🔬 How to evaluate

Stratified split. Exclude call duration because it is unknown before a call.

Choose the moment of prediction before modelling. Duration is available only after the call. Treat the string unknown explicitly, and compare average precision with the test subscription rate. A random holdout does not simulate a later campaign.

### Reference results

| Run | Model | Training | Test | AP |
|---|---|---:|---:|---:|
| Linux x86_64 | Extra Trees | 36168 | 9043 | 0.425485 |
| macOS arm64 | Extra Trees | 36168 | 9043 | 0.426877 |

scikit-learn 1.8.0 · 32 Extra Trees · depth 16 · one worker · seed 42. Fit preprocessing on training only. Stratified 80/20 holdout with seed 42.

These are single reference runs. See the [comparison protocol and reproduction limits](https://github.com/dmoliveira/bench-atlas/blob/main/BENCHMARKS.md) before comparing results across environments.

**Suggested comparison:** Logistic regression, CatBoost. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/222/bank+marketing) · 1.02 MB before extraction. Revision: `bank-full`.

From the repository root with Rust and Make:

```sh
make plan ID=bank
make download ID=bank
make verify ID=bank
make prepare ID=bank
```

Cache directory: `data/raw/bank/bank-full/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [bank.zip](https://archive.ics.uci.edu/static/public/222/bank+marketing.zip) · 1023843 bytes · SHA-256 `e0bf5f5de5b846e2f18e9d90606637267d46dfa260e0f17bb12e605db5efbeb4`

The Rust preparation writes `train.csv`, `test.csv`, zero-based row IDs and `schema.json` under `data/prepared/bank/bank-full/`. `make profile ID=bank` computes statistics without exporting data.

For the optional Python reference:

```sh
make setup-reference
make reference ID=bank
make parity ID=bank
make compare GROUP=bank
```

The labelled CSV splits and score are written to `out/bank/`.


## 📚 Sources and related work

- [Moro, Cortez and Rita · A data-driven approach to predict the success of bank telemarketing](https://doi.org/10.1016/j.dss.2014.03.001)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
