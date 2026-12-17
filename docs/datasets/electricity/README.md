<img align="right" width="88" alt="" src="symbol.webp">

# Electricity

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/electricity/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether the electricity price moves up or down relative to a recent moving average. Half-hourly observations arrive in time order from the Australian power market.

**Steward & edition:** NSW electricity market data · OpenML Electricity dataset 151 · [Original source](https://www.openml.org/d/151)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Australian energy · Online learning |
| Scale | 45,312 |
| Structure | 8 inputs and binary price movement |
| Split | Proposed 1,000 warm-up / 44,312 streamed |
| Primary metric | Rolling accuracy ↑ · higher is better |
| Source evidence | Measured |

NSW electricity market. Compare with persistence. Record drift recovery in a 1,000-row rolling window.

## 🔬 How to evaluate

Preserve row order. Predict before updating each time.

Use the first 1,000 examples only for warm-up. Predict before applying each update and report the rolling window size. Compare with persistence, which is informative when neighbouring labels repeat.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Persistence, incremental SGD. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[OpenML · dataset 151 · terms and attribution](https://www.openml.org/d/151) · 3.09 MB before extraction. Revision: `openml-151-v1`.

From the repository root with Rust and Make:

```sh
make plan ID=electricity
make download ID=electricity
make verify ID=electricity
```

Cache directory: `data/raw/electricity/openml-151-v1/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [electricity.arff](https://openml.org/data/v1/download/2419/electricity.arff) · 3092013 bytes · SHA-256 `2d86fbc74c69a5c04bcde0119bce280dd6d8efa0115987edc75b77ccf024d7f2`

**Integrity check:** ARFF file 2419 matched the OpenML MD5 (8ca97867d960ae029ae3a9ac2c923d34) and contained 45,312 data rows. [Verification source](https://www.openml.org/api/v1/json/data/151).



## 📚 Sources and related work

- [River · online learning implementations](https://github.com/online-ml/river)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
