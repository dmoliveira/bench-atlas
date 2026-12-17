<img align="right" width="88" alt="" src="symbol.webp">

# M5 Forecasting

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/m5/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Forecast unit demand for product-store combinations across three US states. The same forecasts contribute to store, category, state and overall totals.

**Steward & edition:** M Competitions and Walmart · [Original source](https://github.com/Mcompetitions/M5-methods)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Retail · Forecasting |
| Scale | 30,490 series |
| Structure | 3,049 products × 10 stores |
| Split | 1,913 days + 28 validation + 28 evaluation |
| Primary metric | WRMSSE ↓ · lower is better |
| Source evidence | Reported • sign-in required |

30,490 bottom series, 42,840 including aggregates. The evaluation training file contains 1,941 days. See source for the organisers’ Dataset folder and scoring code.

## 🔬 How to evaluate

Use the official hierarchy, weights and 28-day horizon.

Use 28-day rolling origins and recompute scale denominators and dollar-sales weights using the appropriate history at each origin. Reconcile bottom forecasts to the official hierarchy before computing WRMSSE.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Seasonal naive, pooled LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition** · Check live file list. Review the [provider's access conditions](https://github.com/Mcompetitions/M5-methods) before following this recipe. Use your Kaggle account and check the file list before downloading. Keep labels and competition archives local.

```sh
kaggle competitions files m5-forecasting-accuracy --page-size 100
kaggle competitions download m5-forecasting-accuracy -p data/m5 --unzip
```

## 📚 Sources and related work

- [M5 organisers · winning methods, forecasts, scoring and benchmarks](https://github.com/Mcompetitions/M5-methods)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/m5-forecasting-accuracy)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
