<img align="right" width="88" alt="" src="symbol.webp">

# Energy Efficiency

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/energy/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate simulated heating and cooling requirements of residential building designs. Repeated building shapes vary in orientation, glazing area and distribution.

**Steward & edition:** Athanasios Tsanas and Angeliki Xifara · UCI Machine Learning Repository · [Original source](https://archive.ics.uci.edu/dataset/242/energy+efficiency)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Property · Multi-output |
| Scale | 768 |
| Structure | 8 features and 2 responses |
| Split | Proposed 5 grouped folds |
| Primary metric | Per-target RMSE ↓ · lower is better |
| Source evidence | Measured |

Heating and cooling loads. Remove empty spreadsheet padding only.

## 🔬 How to evaluate

Group by building geometry. Preserve both outputs.

Construct geometry groups from compactness, surface, wall and roof areas and height. Hold whole shapes out. Fit preprocessing on training groups and report two RMSE values, one per load.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Multi-output ridge, forest. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/242/energy+efficiency) · 76.3 kB before extraction. Revision: `uci-242`.

From the repository root with Rust and Make:

```sh
make plan ID=energy
make download ID=energy
make verify ID=energy
```

Cache directory: `data/raw/energy/uci-242/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [energy.zip](https://archive.ics.uci.edu/static/public/242/energy+efficiency.zip) · 76321 bytes · SHA-256 `499441eee27929a4b00417f58fd8c63c9cc14b8a71520cd0dd27fcb626738351`



## 📚 Sources and related work

- [Tsanas and Xifara · Accurate quantitative estimation of energy performance of residential buildings](https://doi.org/10.1016/j.enbuild.2012.03.003)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
