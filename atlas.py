"""Prepare deterministic train/test frames and time simple reference estimators."""

import argparse
import gzip
import hashlib
import json
import platform
import shutil
import time
from io import BytesIO
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.request import urlopen
from zipfile import ZipFile

import numpy as np
import pandas as pd
import sklearn
from sklearn.datasets import load_breast_cancer
from sklearn.ensemble import ExtraTreesClassifier, ExtraTreesRegressor
from sklearn.metrics import (
    accuracy_score,
    average_precision_score,
    mean_absolute_error,
    roc_auc_score,
    root_mean_squared_error,
)
from sklearn.model_selection import train_test_split

from sources import urls

ROOT = Path(__file__).resolve().parent
DATA = ROOT / "data"
OUT = ROOT / "out"
CHECK = json.loads((ROOT / "checksums.json").read_text())
ROWS = dict(
    cancer=569,
    housing=20640,
    concrete=1030,
    bank=45211,
    ames=1460,
    fraud=284807,
    cover=581012,
    fashion=70000,
    movies=100000,
    bike=17379,
)
METRICS = dict(
    cancer="ROC-AUC",
    bank="AP",
    fraud="AP",
    cover="Accuracy",
    fashion="Accuracy",
    bike="MAE",
    ames="Log RMSE",
)


def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def fetch(name):
    DATA.mkdir(exist_ok=True)
    p = DATA / name
    if not p.exists():
        with NamedTemporaryFile(dir=DATA, delete=False) as tmp:
            path = Path(tmp.name)
        try:
            with urlopen(urls[name], timeout=120) as response, path.open("wb") as f:
                shutil.copyfileobj(response, f)
            if digest(path) != CHECK[name]:
                raise ValueError(
                    f"Unexpected download for {name}. Check source and licence."
                )
            path.replace(p)
        finally:
            path.unlink(missing_ok=True)
    if digest(p) != CHECK[name]:
        raise ValueError(f"Cached {name} failed SHA-256 verification")
    return p


def member(name, file):
    with ZipFile(fetch(name)) as z:
        return BytesIO(z.read(file))


def fashion(prefix):
    def read(kind, offset):
        with gzip.open(fetch(f"{prefix}-{kind}.gz")) as f:
            return np.frombuffer(f.read(), dtype=np.uint8, offset=offset)

    return (
        pd.DataFrame(read("images-idx3-ubyte", 16).reshape(-1, 784))
        .add_prefix("p")
        .assign(target=read("labels-idx1-ubyte", 8))
    )


def frames(key):
    if key == "fashion":
        return fashion("train"), fashion("t10k")
    if key == "movies":
        return tuple(
            pd.read_csv(
                member("movies.zip", "ml-100k/u1." + part),
                sep="\t",
                names=["user", "item", "target", "timestamp"],
            ).drop(columns="timestamp")
            for part in ("base", "test")
        )
    if key == "cancer":
        x, y = load_breast_cancer(return_X_y=True, as_frame=True)
        df = x.assign(target=1 - y)
    elif key == "housing":
        df = pd.read_csv(fetch("housing.csv")).rename(
            columns={"median_house_value": "target"}
        )
    elif key == "concrete":
        df = pd.read_excel(member("concrete.zip", "Concrete_Data.xls"))
        df.columns = ["cement", "slag", "ash", "water", "plasticiser", "coarse", "fine", "age", "target"]
    elif key == "bank":
        with ZipFile(member("bank.zip", "bank.zip")) as z:
            df = pd.read_csv(z.open("bank-full.csv"), sep=";")
        df = (
            df.drop(columns="duration")
            .assign(target=df.pop("y").eq("yes").astype(int))
            .drop(columns="y")
        )
    elif key == "ames":
        p = DATA / "ames" / "train.csv"
        if not p.exists():
            raise FileNotFoundError(
                "Place Kaggle House Prices train.csv in data/ames/ (see README)"
            )
        df = pd.read_csv(p).drop(columns="Id").rename(columns={"SalePrice": "target"})
    elif key == "fraud":
        df = (
            pd.read_csv(fetch("fraud.zip"))
            .sort_values("Time", kind="stable")
            .rename(columns={"Class": "target"})
        )
    elif key == "cover":
        df = (
            pd.read_csv(
                member("cover.zip", "covtype.data.gz"),
                compression="gzip",
                header=None,
                dtype="int32",
            )
            .add_prefix("x")
            .rename(columns={"x54": "target"})
        )
    elif key == "bike":
        df = pd.read_csv(member("bike.zip", "hour.csv")).sort_values("instant")
        df = df[
            ["season", "yr", "mnth", "hr", "holiday", "weekday", "workingday", "cnt"]
        ].rename(columns={"cnt": "target"})
    else:
        raise KeyError(key)
    if key in ("bike", "fraud"):
        i = int(0.8 * len(df))
        if key == "fraud":
            while df.Time.iloc[i] == df.Time.iloc[i - 1]:
                i -= 1
        return df.iloc[:i], df.iloc[i:]
    return train_test_split(
        df,
        test_size=0.2,
        random_state=42,
        stratify=df.target if key in ("cancer", "bank", "cover") else None,
    )


def load(key):
    train, test = frames(key)
    if len(train) + len(test) != ROWS[key] or list(train) != list(test):
        raise ValueError("Unexpected data shape")
    for df in (train, test):
        if df.target.isna().any():
            raise ValueError("Missing target")
    return train.reset_index(drop=True), test.reset_index(drop=True)


def baseline(key, train, test):
    y = train.target
    truth = test.target
    metric = METRICS.get(key, "RMSE")
    if key == "movies":
        pred = test["item"].map(train.groupby("item").target.mean()).fillna(y.mean())
        return "Item mean", root_mean_squared_error(truth, pred)
    a, b = [d.drop(columns="target") for d in (train, test)]
    for c in a.select_dtypes(exclude="number"):
        a[c], levels = pd.factorize(a[c])
        b[c] = levels.get_indexer(b[c])
    med = a.median().fillna(0)
    a, b = a.fillna(med), b.fillna(med)
    if key == "ames":
        y, truth = np.log(y), np.log(truth)
    cls = metric in ("ROC-AUC", "Accuracy", "AP")
    model = (ExtraTreesClassifier if cls else ExtraTreesRegressor)(
        n_estimators=32, max_depth=16, n_jobs=1, random_state=42
    )
    model.fit(a, y)
    pred = (
        model.predict_proba(b)[:, 1]
        if metric in ("ROC-AUC", "AP")
        else model.predict(b)
    )
    score = {
        "ROC-AUC": roc_auc_score,
        "AP": average_precision_score,
        "Accuracy": accuracy_score,
        "MAE": mean_absolute_error,
    }.get(metric, root_mean_squared_error)
    return "Extra Trees", score(truth, pred)


def run(key, export=False):
    train, test = load(key)
    folder = OUT / key
    folder.mkdir(exist_ok=True, parents=True)
    if export:
        train.to_csv(folder / "train.csv", index=False)
        test.to_csv(folder / "test.csv", index=False)
    start = time.perf_counter()
    model, score = baseline(key, train, test)
    result = dict(
        id=key,
        train=len(train),
        test=len(test),
        features=len(train.columns) - 1,
        missing=int(train.isna().sum().sum() + test.isna().sum().sum()),
        model=model,
        metric=METRICS.get(key, "RMSE"),
        score=float(score),
        seconds=round(time.perf_counter() - start, 3),
        python=platform.python_version(),
        sklearn=sklearn.__version__,
        machine=platform.machine(),
    )
    (folder / "result.json").write_text(json.dumps(result, indent=2, allow_nan=False))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dataset", choices=[*ROWS, "public", "p1"])
    parser.add_argument(
        "--export", action="store_true", help="Also write split CSVs under out/"
    )
    args = parser.parse_args()
    failed = False
    for key in ROWS:
        if args.dataset not in ("public", "p1", key) or (
            args.dataset == "public" and key == "ames"
        ):
            continue
        try:
            print(run(key, args.export), flush=True)
        except Exception as exc:
            failed = True
            print(key, str(exc), flush=True)
    raise SystemExit(int(failed))
