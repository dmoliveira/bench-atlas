<img align="right" width="88" alt="" src="symbol.webp">

# Adult Census Income

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/adult/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Predict whether income exceeds USD 50,000 using demographic and employment attributes. The release includes a survey weight and missing categorical values.

**Steward & edition:** Barry Becker and Ronny Kohavi · 1994 US Census extract, UCI · [Original source](https://archive.ics.uci.edu/dataset/2/adult)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Demographics · Classification |
| Scale | 48,842 |
| Structure | 14 inputs, two income bands |
| Split | 32,561 train / 16,281 test |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | Measured |

Ignore test preamble, remove trailing label periods and trim whitespace. Treat ? as missing.

## 🔬 How to evaluate

Report calibration and subgroup error rates with counts. Avoid individual decisions.

Preserve the original files and document the role of fnlwgt. Report unweighted and weighted estimates separately if both are used. Include subgroup support, uncertainty, calibration and error rates. This study does not validate individual decisions.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Logistic regression, CatBoost. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation


[UCI Machine Learning Repository · terms and attribution](https://archive.ics.uci.edu/dataset/2/adult) · 620.2 kB before extraction. Revision: `uci-2`.

From the repository root with Rust and Make:

```sh
make plan ID=adult
make download ID=adult
make verify ID=adult
```

Cache directory: `data/raw/adult/uci-2/`. Verify the original bytes before unpacking. The local receipt records retrieval times.

- [adult.zip](https://archive.ics.uci.edu/static/public/2/adult.zip) · 620237 bytes · SHA-256 `7537312dd56c2b98035880805ce99e68183a30ee468aa5329d6df0fbb3cc21bb`



## 📚 Sources and related work

- [Fairlearn · assessment and mitigation examples](https://github.com/fairlearn/fairlearn)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
