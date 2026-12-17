<img align="right" width="88" alt="" src="symbol.webp">

# Home Credit Default Risk

[Interactive atlas](https://dmoliveira.github.io/bench-atlas/datasets/credit/) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)

Estimate repayment risk using an application and earlier bureau, balance, credit card and instalment histories. One customer may contribute many historical records.

**Steward & edition:** Home Credit · Kaggle · [Original source](https://www.kaggle.com/competitions/home-credit-default-risk)

## 📊 Dataset profile

| Property | Details |
|---|---|
| Domain | Lending · Classification |
| Scale | 308k applicants |
| Structure | 122 columns in application_train.csv |
| Split | 307,511 labelled / 48,744 blind |
| Primary metric | ROC-AUC ↑ · higher is better |
| Source evidence | Reported • sign-in required |

24,825 positives (8.07%). Count applicants separately from their bureau and loan histories.

## 🔬 How to evaluate

Split by applicant before joining credit histories.

Create folds on SK_ID_CURR. Aggregate child records before joining, preserve customers with no history and check row counts after every join. Derive overdue-payment features only from information available at application time.

No local reference score is published for this workload. External numbers, where cited, depend on the source study's split and training budget.

**Suggested comparison:** Aggregations + LightGBM. Select hyperparameters without using the final evaluation labels.

## 📦 Access and preparation

**Kaggle competition** · Check live file list. Review the [provider's access conditions](https://www.kaggle.com/competitions/home-credit-default-risk) before following this recipe. Use your Kaggle account and check the file list before downloading. Keep labels and competition archives local.

```sh
kaggle competitions files home-credit-default-risk --page-size 100
kaggle competitions download home-credit-default-risk -p data/credit --unzip
```

## 📚 Sources and related work

- [Home Credit · first-place solution discussion](https://www.kaggle.com/competitions/home-credit-default-risk/discussion/64821)
- [Statistics and edition reference · jkunst.com](https://jkunst.com/risk3r/reference/home_credit_application.html)
- [SDK, access notes and troubleshooting](https://github.com/dmoliveira/bench-atlas/blob/main/START_HERE.md)
