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
| Source evidence | File manifest checked |

NSW electricity market. Compare with persistence. Record drift recovery in a 1,000-row rolling window.

## 🔬 How to evaluate

Preserve row order. Predict before updating each time.

Use the first 1,000 examples only for warm-up. Predict before applying each update and report the rolling window size. Compare with persistence, which is informative when neighbouring labels repeat.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Persistence, incremental SGD. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**scikit-learn** · Cache dependent. Review the [provider's access conditions](https://www.openml.org/d/151) before following this recipe.

```sh
python -c "from sklearn.datasets import fetch_openml; print(fetch_openml(data_id=151,data_home='data/electricity').data.shape)"
```

## 📚 Sources and related work

- [River · online learning implementations](https://github.com/online-ml/river)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
