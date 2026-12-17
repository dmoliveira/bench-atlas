<img align="right" width="88" alt="" src="symbol.webp">

# NYC Yellow Taxi

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/taxi/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate yellow taxi trip duration at pickup for January 2024. Timestamps and location codes describe trips, not continuous vehicle trajectories.

**Steward & edition:** New York City Taxi and Limousine Commission · [Original source](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Transport · Geospatial regression |
| Scale | 2,964,624 trips |
| Structure | 19 raw columns |
| Split | January 2024, proposed last 7 days held out |
| Primary metric | MAE ↓ · lower is better |
| Source evidence | Measured |

260 distinct pickup IDs before cleaning. Filter out-of-month and invalid trips. Report exclusions. Use a time embargo for trips crossing cut-off.

## 🔬 How to evaluate

Predict duration at pickup. Remove drop-off time and all post-trip values from features.

Calculate duration from the timestamps only for labels. Reject invalid trips, disclose out-of-month records and exclude training trips ending after the cutoff. Distances, fares, tips and drop-off fields are not pickup-time predictors.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Median by pickup zone, GBDT. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[New York City Taxi and Limousine Commission · terms and attribution](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) · 49.96 MB before extraction. Revision: `yellow-2024-01`.

From the repository root with Rust and Make:

```sh
make plan ID=taxi
make download ID=taxi
make verify ID=taxi
```

Cache directory: `data/raw/taxi/yellow-2024-01/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [yellow_tripdata_2024-01.parquet](https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-01.parquet) · 49961641 bytes · SHA-256 `c4d59da7bbc8abaeeeb1727947ee93d9891a71acb42854bd80db1571b2030510`



## 📚 Sources and related work

- [NYC TLC · trip records and data dictionaries](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page)
- [Related resource · github.com](https://github.com/duckdb/duckdb)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
