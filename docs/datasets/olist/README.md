<img align="right" width="88" alt="" src="symbol.webp">

# Olist

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/olist/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether a purchase will arrive later than its estimated delivery date. The release connects orders to products, payments, sellers and customers in Brazil.

**Steward & edition:** Olist · Brazilian E-Commerce Public Dataset · [Original source](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Brazilian commerce · Relational classification |
| Scale | 99,441 orders |
| Structure | 9 CSV tables, 112,650 order items |
| Split | Proposed time-based 80/10/10 |
| Primary metric | AP ↑ · higher is better |
| Source evidence | Measured |

Aggregate items and payments before joining orders. Check customer_unique_id. Handle undelivered orders separately.

## 🔬 How to evaluate

Predict late delivery at purchase. Use known-at-order features and completed historical labels only.

Define an order's prediction time and when the actual delivery label becomes available. Avoid multiplying rows on joins. Record how cancellations and orders with incomplete follow-up are handled; reviews are post-delivery information.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Temporal logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[Olist · Kaggle · terms and attribution](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce) · 44.72 MB before extraction. Revision: `brazilian-ecommerce`.

From the repository root with Rust and Make:

```sh
make plan ID=olist
make download ID=olist
make verify ID=olist
```

Cache directory: `data/raw/olist/brazilian-ecommerce/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [olist.zip](https://www.kaggle.com/api/v1/datasets/download/olistbr/brazilian-ecommerce) · 44717580 bytes · SHA-256 `967e41e04fc306fe604e2a693f488995a8b41e5047418f8a5c8e4abd6deca784`



## 📚 Sources and related work

- [Olist · data schema and example analyses](https://www.kaggle.com/datasets/olistbr/brazilian-ecommerce/data)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
