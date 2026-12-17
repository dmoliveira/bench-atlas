<img align="right" width="88" alt="" src="symbol.webp">

# RetailRocket

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/rocket/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict the next product interaction from time-ordered views, cart additions and purchases. Product attributes change throughout the observation period.

**Steward & edition:** Retail Rocket · e-commerce event logs · [Original source](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Commerce · Sequential recommendation |
| Scale | 2,756,101 events |
| Structure | 4 CSVs covering events, categories and item properties |
| Split | Proposed last 14 days test, preceding 14 validation |
| Primary metric | Recall@20 ↑ · higher is better |
| Source evidence | Measured |

Views, add-to-cart and transactions. Report purchase-only results separately. No future catalogue data.

## 🔬 How to evaluate

Use time-aware item properties and a fixed candidate universe.

Join an event to the latest property value already available. Use the preceding 14 days to select hyperparameters and hold out the final 14 days. State the session gap and whether repeated purchases are eligible.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Popularity, item co-visitation. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Retail Rocket · Kaggle · terms and attribution](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset) · 304.72 MB before extraction. Revision: `ecommerce-dataset`.

From the repository root with Rust and Make:

```sh
make plan ID=rocket
make download ID=rocket MAX_MIB=291
make verify ID=rocket
```

Cache directory: `data/raw/rocket/ecommerce-dataset/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [rocket.zip](https://www.kaggle.com/api/v1/datasets/download/retailrocket/ecommerce-dataset) · 304719974 bytes · SHA-256 `5dc06173eaa4a4d3b0a5f6afc4daffb0218d95e409aaacba5fdaa0214eacf2a2`



## 📚 Sources and related work

- [Retail Rocket · event and property dictionaries](https://www.kaggle.com/datasets/retailrocket/ecommerce-dataset/data)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
