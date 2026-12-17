![Bench Atlas, mountains and a rising sun](docs/hero.png)

# Bench Atlas

![Phase](https://img.shields.io/badge/P1-10_loaders-007970) ![Measured](https://img.shields.io/badge/baselines-9-174361) ![Python](https://img.shields.io/badge/Python-3.12-cc5a12) ![Catalogue](https://img.shields.io/badge/datasets-50-684881)

Choose a dataset, generate a repeatable split and test your own ML library against a simple reference model. CSV exports work with Rust, Python and other runtimes.

[Start here](START_HERE.md) · [Priority queue](PRIORITIES.md) · [Offline explorer](docs/index.html) · [Download commands and stats](DOWNLOADS.md) · [All 50 datasets](DATASETS.md) · [Run statistics](docs/results.json) · [Release notes](CHANGELOG.md)

## 🧭 Start with a small run

From the project directory, use Python 3.12 and Git. The first example works offline after installation.

```bash
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install -r requirements.txt
python -m unittest -v
python atlas.py cancer --export
```

Read the two CSVs in `out/cancer/` with your preferred library. Train on train.csv with the column named `target` as the response. Evaluate once on test.csv. Compare the probability of malignancy with the reference ROC-AUC in result.json.

```python
from atlas import load
train, test = load("bank")
X_train = train.drop(columns="target")
y_train = train["target"]
print(X_train.shape, y_train.mean())
```

## 📊 P1 field results

These are single local runs, with 1,120,648 observations across nine datasets. They provide reproducibility checks. Each metric has its own scale.

Dataset ID | Train | Test | Features | Reference | Score
---|---:|---:|---:|---|---:
cancer | 455 | 114 | 30 | Extra Trees | ROC-AUC 0.9970
housing | 16,512 | 4,128 | 9 | Extra Trees | RMSE 54,986.0454
concrete | 824 | 206 | 8 | Extra Trees | RMSE 5.4646
bank | 36,168 | 9,043 | 15 | Extra Trees | AP 0.4255
fraud | 227,845 | 56,962 | 30 | Extra Trees | AP 0.7951
cover | 464,809 | 116,203 | 54 | Extra Trees | Accuracy 0.7594
fashion | 60,000 | 10,000 | 784 | Extra Trees | Accuracy 0.8602
movies | 80,000 | 20,000 | 2 | Item mean | RMSE 1.0334
bike | 13,903 | 3,476 | 7 | Extra Trees | MAE 71.6756
ames | 1,168 | 292 | 79 | Local Kaggle file required | Pending

## 🏃 Run the suite

```bash
python atlas.py public          # nine datasets, no competition file
python atlas.py fashion --export
python atlas.py p1 --export     # all ten, after preparing Ames
```

> [!IMPORTANT]
> Download [House Prices](https://www.kaggle.com/competitions/house-prices-advanced-regression-techniques/data) through your own competition account. Place the original labelled train.csv in `data/ames/`. The local log RMSE uses a holdout from this file. It cannot be compared directly with the private leaderboard.

The other loaders use scikit-learn's bundled data or download on demand. The first network run requires access to UCI, GroupLens, Kaggle and GitHub. Downloads are checked against [SHA-256 hashes](checksums.json). If a provider changes an archive, verify its version before updating a hash. If Kaggle requires sign-in for fraud data, place the original unmodified dataset ZIP at `data/fraud.zip`. The checksum must match. Raw data, splits and local results stay out of Git. Each provider retains its own terms, including GroupLens usage restrictions. Review the [source links](DATASETS.md) before use or redistribution.

## 🔬 Reproduce a comparison

- Use seed 42 and the exported split. Random partitions use a 20% holdout. Bank, cancer and cover use stratification. Bike and fraud use a chronological holdout. MovieLens uses u1 and Fashion-MNIST uses the official split.
- The reference uses 32 Extra Trees, maximum depth 16 and one worker. Categories follow training order with unseen values encoded as -1. Numerical imputation uses training medians. MovieLens uses the training item mean with a global fallback.
- AP means average precision. Housing predicts dollars in the Géron edition. Its features and units differ from scikit-learn's California loader. Bike uses calendar information only. The local Ames target uses natural logs for modelling and scoring.
- Use validation folds within training for tuning. Record the hardware, versions, threads and tuning budget. Report training, inference and peak memory separately. The JSON seconds field covers preprocessing through scoring in a single run, excluding loading and CSV export. It is unsuitable for a speed ranking.
- For reference implementations see [Surprise](https://surpriselib.com/), [Fashion-MNIST](https://github.com/zalandoresearch/fashion-mnist#benchmark) and [scikit-learn forecasting](https://scikit-learn.org/stable/auto_examples/applications/plot_time_series_lagged_features.html). Match splits and features before comparing scores.

## 🗺️ Roadmap

1. **P1 · Core**. Ten loaders. Validate Ames with competition data and add Rust parity results.
2. **P2 · Industry**. Start with [Home Credit's winning solution](https://www.kaggle.com/competitions/home-credit-default-risk/discussion/64821), Rossmann and MSLR. Add leak checks and fixed evaluation folds before publishing scores.
3. **P3 · Research**. Start with HIGGS, [M5 winning code](https://github.com/Mcompetitions/M5-methods) and [OTTO](https://github.com/otto-de/recsys-dataset). Record memory requirements and provide small development subsets where permitted.

4. **P4 · Advanced ML**. Sparse multi-label, survival, online learning, causal effects and approximate search.
5. **P5 · Specialised ML**. Audio, object detection, event streams, graphs and retrieval.

P2 through P5 have source recipes only. For a new loader include provenance, access terms, schema checks, split logic, a test and a measured baseline.

## 🛠 Maintain the site

Edit synthetic.psv, catalogue.psv, downloads.json and site.html. Run `python build.py` to regenerate the guide and static site. After running all nine public datasets, use `python build.py --refresh` to replace the published snapshot. Preview with `python -m http.server 8000 -d docs`. Pages serves main from /docs.

The initial publisher is specific to dmoliveira. It creates a public GitHub repository, pushes only the initial project files from a fresh extraction, enables Pages and creates release v0.2.1. Run it with `bash publish.sh` in that fresh directory. Requires Git and GitHub CLI with repository, workflow and Pages access. A failed Pages or release step can be retried from the same directory.
