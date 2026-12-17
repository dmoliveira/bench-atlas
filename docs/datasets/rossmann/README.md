<img align="right" width="88" alt="" src="symbol.webp">

# Rossmann Store Sales

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/rossmann/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Forecast daily store sales using promotions, holidays, competition and shop attributes. The challenge asks for up to six weeks ahead across a network of German stores.

**Steward & edition:** Rossmann · Kaggle · [Original source](https://www.kaggle.com/competitions/rossmann-store-sales)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Retail · Forecasting |
| Scale | 1M rows |
| Structure | 1,115 stores, daily sales |
| Split | 1,017,209 train / 41,088 blind |
| Primary metric | RMSPE ↓ · lower is better |
| Source evidence | Reported • sign-in required |

Join store.csv by Store. Customers is absent at forecast time. Hold back the last six weeks.

## 🔬 How to evaluate

Backtest the final six weeks. Exclude zero sales when scoring.

Split all stores on the same dates. Use prior sales only where the lag is available at the forecast origin. Validate store closures separately and apply the competition rule for zero-sales days in RMSPE.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Seasonal naive, entity embeddings. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition** · Check live file list. Review the [provider's access conditions](https://www.kaggle.com/competitions/rossmann-store-sales) before following this recipe. Use your Kaggle account and check the file list before downloading. Keep labels and competition archives local.

```sh
kaggle competitions files rossmann-store-sales --page-size 100
kaggle competitions download rossmann-store-sales -p data/rossmann --unzip
```

## 📚 Sources and related work

- [Guo and Berkhahn · Entity Embeddings of Categorical Variables](https://arxiv.org/abs/1604.06737)
- [Statistics and edition reference · github.com](https://github.com/paulhendricks/kaggle-rossmann-store-sales/blob/master/data/original/README.md)
- [Related resource · www.kaggle.com](https://www.kaggle.com/competitions/rossmann-store-sales/writeups/neokami-inc-code-sharing-3rd-place-category-embedd)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
