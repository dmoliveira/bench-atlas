<img align="right" width="88" alt="" src="symbol.webp">

# Criteo Uplift v2.1

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/uplift/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate incremental visits or conversions from random assignment to an advertising campaign. Assignment and actual exposure are distinct variables.

**Steward & edition:** Criteo AI Lab · corrected uplift modelling release · [Original source](https://ailab.criteo.com/criteo-uplift-prediction-dataset/)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Advertising · Causal inference |
| Scale | 13,979,592 |
| Structure | 12 covariates, treatment, exposure, visit, conversion |
| Split | Proposed 80/10/10 |
| Primary metric | AUUC ↑ · higher is better |
| Source evidence | File manifest checked |

Use corrected version. Reject 25,309,483-row release. Treatment ~85%, conversion ~0.292%. Record uplift normalisation.

## 🔬 How to evaluate

Exclude exposure from inputs. Stratify by assignment and outcome.

Use the v2.1 file only. Exclude exposure and all outcomes from pretreatment features. Define the response, treatment fraction and uplift-curve normalisation. Compare with a random ranking under the same convention.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Two-model logistic regression. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Direct download** · ~297 MB CSV.gz. Review the [provider's access conditions](https://ailab.criteo.com/criteo-uplift-prediction-dataset/) before following this recipe.

```sh
mkdir -p data/uplift
curl -fL --retry 3 -o data/uplift/criteo-research-uplift-v2.1.csv.gz 'https://huggingface.co/datasets/criteo/criteo-uplift/resolve/2424920019e49d52d72c13ac1143ec5d53af276b/criteo-research-uplift-v2.1.csv.gz'
```

## 📚 Sources and related work

- [Criteo · uplift prediction dataset and correction notice](https://ailab.criteo.com/criteo-uplift-prediction-dataset/)
- [Related resource · huggingface.co](https://huggingface.co/datasets/criteo/criteo-uplift)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
