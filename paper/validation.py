"""Audit the TabRivet partitions and vary only the MovieLens validation draw."""

import argparse
from hashlib import file_digest, sha256
import json
from pathlib import Path

import numpy as np
import pandas as pd
from sklearn.model_selection import GroupShuffleSplit, train_test_split


HERE = Path(__file__).resolve().parent
DOCS = HERE.parent / "docs"


def verified(folder, profile, part, ext):
    path = folder / f"{part}.{ext}"
    with path.open("rb") as stream:
        if file_digest(stream, "sha256").hexdigest() != profile[part][f"{ext}_sha256"]:
            raise ValueError(f"Different Atlas export: {profile['id']} {path.name}")
    return path


def partitions(key, folder, profile, boundary, ids):
    """Reconstruct membership with only the fields needed by each splitting rule."""
    outer = np.arange(boundary)
    test = np.arange(boundary, len(ids))
    train_file = folder / "train.csv"
    if key in ("har", "concrete", "mixtures"):
        if key == "har":
            groups = np.loadtxt(folder / "train.groups", dtype=int)
        else:
            rows = pd.concat([pd.read_csv(folder / f"{p}.csv", float_precision="round_trip")
                              for p in ("train", "test")], ignore_index=True)
            ingredients = rows.drop(columns=["age", "target"])
            groups = np.unique(ingredients.to_numpy(), axis=0, return_inverse=True)[1]

        def split_groups(indices, fraction):
            splitter = GroupShuffleSplit(1, test_size=fraction, random_state=42)
            a, b = next(splitter.split(indices, groups=groups[indices]))
            return indices[a], indices[b]

        if key == "mixtures":
            outer, test = split_groups(np.argsort(ids), 0.2)
        fit, valid = split_groups(outer, 0.15)
    elif key in ("bike", "fraud"):
        cut = int(0.85 * boundary)
        if key == "fraud":
            times = pd.read_csv(train_file, usecols=["Time"]).Time.to_numpy()
            cut = np.searchsorted(times, times[cut])
        fit, valid = outer[:cut], outer[cut:]
    else:
        labels = None
        if key in ("bank", "cancer", "cover", "fashion", "imdb", "news"):
            labels = pd.read_csv(train_file, usecols=["target"]).target
        fit, valid = train_test_split(outer, test_size=0.15, random_state=42, stratify=labels)
        fit.sort()
        valid.sort()
    fit = np.random.RandomState(42).permutation(fit)
    return {"fit": fit, "valid": valid, "test": test}


def ratings(folder, parts):
    """Reuse one predictor and one test file throughout. Never select a draw by score."""
    train = pd.read_csv(folder / "train.csv")
    test = pd.read_csv(folder / "test.csv")
    items = train["item"].to_numpy()
    scores = train.target.to_numpy()
    query = test["item"].to_numpy()
    truth = test.target.to_numpy()

    def predict(ix):
        counts = np.bincount(items[ix], minlength=query.max() + 1)[query]
        totals = np.bincount(items[ix], weights=scores[ix], minlength=query.max() + 1)[query]
        pred = np.full(len(query), scores[ix].mean())
        np.divide(totals, counts, where=counts > 0, out=pred)
        return counts, pred

    def rmse(pred):
        return float(np.sqrt(np.mean((truth - pred) ** 2)))

    full, a = predict(np.arange(len(train)))
    reduced, b = predict(parts["fit"])
    newly_unseen = (full > 0) & (reduced == 0)
    if not np.all(full[newly_unseen] == 1) or not np.isin(query[newly_unseen], items[parts["valid"]]).all():
        raise ValueError("Check the histories of films moved into validation")
    # Probability that all k ratings of a film fall in a uniform holdout, by k.
    history = np.bincount(full)
    k = np.arange(len(history) - 1)
    survival = np.r_[1., np.cumprod((len(parts["valid"]) - k) / (len(train) - k))]
    trials = []
    for seed in range(100):
        order = np.random.RandomState(seed).permutation(len(train))
        fit = order[len(parts["valid"]):]
        counts, pred = predict(fit)
        if seed == 42:
            np.testing.assert_array_equal(b, pred)
        change = (pred - truth) ** 2 - (a - truth) ** 2
        trials.append({"unseen": int((counts == 0).sum()), "rmse": round(rmse(pred), 12),
                       "seen_delta_sse": round(float(change[counts > 0].sum()), 10),
                       "total_delta_sse": round(float(change.sum()), 10)})
    by_history = {}
    for name, mask in [("seen_in_both", reduced > 0), ("validation_only", newly_unseen),
                       ("unseen_in_both", full == 0)]:
        by_history[name] = {
            "ratings": int(mask.sum()), "films": int(np.unique(query[mask]).size),
            "changed": int(np.count_nonzero(a[mask] != b[mask])),
            "delta_sse": round(float(np.sum(((b - truth) ** 2 - (a - truth) ** 2)[mask])), 10),
        }
    return {"full_rmse": round(rmse(a), 12), "single_history": int(history[1]),
            "expected_unseen": round(float(history @ survival), 10),
            "by_history": by_history, "draws": trials}


def mixtures(folder, split):
    """Count test rows with the same seven ingredients, irrespective of curing age."""
    rows = pd.concat([pd.read_csv(folder / f"{p}.csv", float_precision="round_trip")
                      for p in ("train", "test")], ignore_index=True)
    keys = list(rows.drop(columns=["age", "target"]).itertuples(index=False, name=None))
    fit, valid, test = ({keys[i] for i in split[p]} for p in ("fit", "valid", "test"))
    if fit & valid:
        raise ValueError("Mixtures shared by fit and validation")
    return {k: sum(keys[i] in group for i in split["test"])
            for k, group in [("fit", fit), ("valid", valid), ("new", test - fit - valid)]}


def audit(prepared, movies_only):
    study = json.loads((HERE / "evidence/tabrivet.json").read_text())
    raw = (DOCS / "profiles.json").read_bytes()
    if sha256(raw).hexdigest() != study["profile_sha256"]:
        raise ValueError("Expected the same Atlas profile as the TabRivet study")
    profiles = {d["id"]: d for d in json.loads(raw)}
    verified_ids = {}
    concrete = {}
    for key, task in study["splits"].items():
        if movies_only and key != "movies":
            continue
        profile = profiles["concrete" if key == "mixtures" else key]
        folder = prepared / profile["id"] / profile["revision"]
        source = []
        for part in ("train", "test"):
            verified(folder, profile, part, "csv")
            if "groups_sha256" in profile[part]:
                verified(folder, profile, part, "groups")
            source.append(np.loadtxt(verified(folder, profile, part, "ids"), dtype="<i8"))
        ids = np.concatenate(source)
        split = partitions(key, folder, profile, len(source[0]), ids)
        hashes = {p: sha256(ids[ix].astype("<i8").tobytes()).hexdigest() for p, ix in split.items()}
        if (len(ids) != np.unique(ids).size or len(ids) != profile["rows"]
                or not np.array_equal(np.sort(np.concatenate(list(split.values()))), np.arange(len(ids)))
                or hashes != task["ids"]
                or [len(ix) for ix in split.values()] != task["rows"]):
            raise ValueError(f"{key}: ordered partitions do not match TabRivet")
        verified_ids[key] = hashes
        if key == "movies":
            movies = ratings(folder, split)
        if key in ("concrete", "mixtures"):
            concrete[key] = mixtures(folder, split)
            if concrete[key] != task["history"]:
                raise ValueError("Mixture counts disagree with the published slices")
    result = {"ordered_ids": verified_ids, "movies": movies}
    if concrete:
        result["concrete"] = concrete
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("prepared", type=Path, help="Root of the Atlas prepared exports")
    parser.add_argument("--movies-only", action="store_true", help="Reproduce just the paired MovieLens analysis")
    args = parser.parse_args()
    print(json.dumps(audit(args.prepared, args.movies_only), indent=2))
