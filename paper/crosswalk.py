"""Trace the first and ninth Scikit-learn in Rust studies to their recordings."""

from collections import Counter
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen


REVISION = "80078861dd545602c90263df31d54d1d9f72a147"
FIRST = "d6ef0ff47b596652bea06a0f78a0654c102d28dbea541c5607551fcb5419b693"
NINTH = "7c37f7c25c96fce7853a3c61e073c51c1a88eaad6de10b6dad453c9f9cd8c68e"


def recording(folder, digest):
    url = (f"https://raw.githubusercontent.com/dmoliveira/scikit-learn-in-rust/{REVISION}"
           f"/docs/research/{folder}/screen.jsonl")
    with urlopen(url, timeout=30) as response:
        data = response.read()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected recording: {folder}")
    return [json.loads(line) for line in data.splitlines()[1:]]  # Skip the environment header.


def match(case, datasets, profiles):
    key = case["name"]
    source = case["source"]
    edition = datasets[key]["native"]
    if not edition:
        if "competition" not in datasets[key]["download"]:
            raise ValueError(f"Unexpected unpinned source: {key}")
        return "id_only"
    if key in profiles:
        profile = profiles[key]
        hashes = {f"{part}.{field}": profile[part][f"{field}_sha256"]
                  for part in ("train", "test") for field in ("csv", "ids", "groups")
                  if f"{field}_sha256" in profile[part]}
        kind = "prepared"
    else:
        hashes = {name: item["sha256"] for name, item in edition["files"].items()}
        kind = "source"
    if source["revision"] != edition["revision"] or source["hashes"] != hashes:
        raise ValueError(f"Revision or digest mismatch: {key}")
    return kind


def energy_folds(cases):
    folds = {}
    for case in cases:
        if case["name"] != "energy":
            continue
        tag = case["tag"]
        if (tag in folds or case["estimator"] != "Ridge" or case["options"] != {"alpha": 1.0}
                or case["metric"] != "load_rmse" or case["target_shape"] != [case["shape"][0], 2]):
            raise ValueError(f"Check Energy configuration: {tag}")
        folds[tag] = {key: case[key] for key in (
            "sha256", "truth_sha256", "shape", "quality", "ridge_errors")}
    return folds


def main():
    first = recording("benchatlas-746357ff", FIRST)
    ninth = recording("benchatlas-v9", NINTH)
    changed = [c for c in first if c["quality"]["rust"]["sha256"] != c["quality"]["baseline"]["sha256"]]
    if any(c["estimator"] != "Ridge" for c in changed):
        raise ValueError("Check the first study's non-identical Rust outputs")
    summary = {"sha256": FIRST, "ids": len({c["name"] for c in first}), "cases": len(first),
               "changed": [f'{c["name"]} {c["tag"]}'.strip() for c in changed]}
    folds = energy_folds(ninth)
    if folds != energy_folds(first):
        raise ValueError("Energy inputs, targets or outputs changed between studies")
    docs = Path(__file__).resolve().parents[1] / "docs"
    datasets = {d["id"]: d for d in json.loads((docs / "manifest.json").read_text())["datasets"]}
    profiles = {d["id"]: d for d in json.loads((docs / "profiles.json").read_text())}
    counts = {k: Counter() for k in ("prepared", "source", "id_only")}
    for case in ninth:
        counts[match(case, datasets, profiles)][case["name"]] += 1
    print(json.dumps({"revision": REVISION, "sha256": NINTH, **counts,
                      "first_screen": summary, "energy": folds}, indent=2))


if __name__ == "__main__":
    main()
