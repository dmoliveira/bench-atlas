"""Extract the paper's TabRivet evidence from the pinned public benchmark records."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from math import isclose
from pathlib import Path
from statistics import mean, median
from urllib.request import urlopen


ROOT = Path(__file__).resolve().parents[1]
REVISION = "fa467c8a563f0788e9ccd40168814538ee3261f0"
BASE = f"https://raw.githubusercontent.com/dmoliveira/tabrivet-rust-tabular-deep-learning/{REVISION}"
PINS = {
    "results.json": "239d6a647a3e1db85bfdfea267a1ef3a532dbdf93fc76368d68bda803471f467",
    "sensitivity.json": "0bd4a306b5e63ba5c0af7536503dd90a184640bce7bf71147b0c16bee0b1592d",
    "progress.json": "8579f41dfa8d7bc480e23ae420c4cc510c106d71240e05f4e05e3030088e0b1e",
    "cycles/001.json": "55f0de5d2b97879cb392e7df7eb6df2ef3a8e7d9e2067800d9ea1016dd958cc7",
    "cycles/002.json": "419ae4641bb64ec892b6c31d62c8c3872936dd00377df4bbf9d41d987820c5f3",
    "cycles/003.json": "2e9cc74df68dcf3b9c4a56ec3c20a73428d5a6093fde89f316b8686acecfc026",
    "cycles/004.json": "8c7fe21b1a989f61d104ddcec65aaa3ffcc68a0a0c7d359c614087d2fad4abf6",
    "cycles/005.json": "eedfa3a556cf30a9f750bb5c6a9835701e229785f0a98d37f7ccf883e0cb0b86",
    "cycles/006.json": "65ef53e01d311de0e48bded8e4c9d73fd8bb44718f55a146e91d8f5b39287e96",
}
SEEDS = [42, 7, 123]


def read(name, checkout):
    folder = "docs/benchmarks" if name == "progress.json" else "benchmarks/bench_atlas"
    if checkout:
        raw = (checkout / folder / name).read_bytes()
    else:
        with urlopen(f"{BASE}/{folder}/{name}", timeout=30) as response:
            raw = response.read()
    if sha256(raw).hexdigest() != PINS[name]:
        raise ValueError(f"Unexpected TabRivet record: {name}")
    return json.loads(raw)


def signature(task):
    # cycles/ records bind each comparison to the original split and matrix digests.
    matrices = {k: [task[k]["hashes"], task[k]["width"]]
                for k in ("input", "ramp_input") if k in task}
    inputs = [task["partitions"], task["source_sha256"], matrices]
    return sha256(json.dumps(inputs, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def check_pass(original, cycle):
    if cycle["manifest"]["baseline"] != PINS["results.json"]:
        raise ValueError("Different study baseline")
    counts = {}
    for group in ("main", "followup"):
        counts[group] = 0
        if original[group].keys() != cycle[group].keys():
            raise ValueError(f"Changed comparison set: {group}")
        for key, task in original[group].items():
            new = cycle[group][key]
            metric = task["primary"]
            if signature(task) != new["inputs"] or metric != new["primary"]:
                raise ValueError(f"Changed inputs or metric: {key}")
            for a, b in zip(task["runs"], new["runs"], strict=True):
                if (a["engine"], a["seed"], a["answers_sha256"], a["metrics"][metric]) != (
                        b["engine"], b["seed"], b["answers"], b["metrics"][metric]):
                    raise ValueError(f"Changed prediction export or primary score: {key}")
                counts[group] += 1
    return counts


def paired_runs(task, engine):
    rows = [r for r in task["runs"] if r["engine"] == engine]
    if [r["seed"] for r in rows] != SEEDS:
        raise ValueError(f"Expected the three prespecified seeds for {engine}")
    return rows


def split_records(original, sensitivity, profiles):
    if (sensitivity["inputs"]["results.json"] != PINS["results.json"]
            or set(sensitivity["tasks"]) != profiles.keys() | {"mixtures"}):
        raise ValueError("Unexpected paired analysis")
    records = {}
    for key, analysis in sensitivity["tasks"].items():
        task = original["main"][key]
        profile = profiles["concrete" if key == "mixtures" else key]
        if (task["revision"] != profile["revision"]
                or sorted(task["source_sha256"]) != sorted(f["sha256"] for f in profile["inputs"])):
            raise ValueError(f"Different source edition: {key}")
        parts = task["partitions"]
        metric = task["primary"]
        scores = {engine: [r["metrics"][metric] for r in paired_runs(task, engine)]
                  for engine in ("native", "tree")}
        # All differences in the source are oriented to favour the neural/native recipe.
        delta = mean(scores["native"]) - mean(scores["tree"])
        if metric in ("rmse", "mae"):
            delta = -delta
        interval = analysis["pairs"]["native-tree"]
        if not isclose(delta, interval[0], abs_tol=1e-10) or analysis["excluded"]:
            raise ValueError(f"Unmatched score or incomplete resampling: {key}")
        records[key] = {
            "rows": [parts[p]["rows"] for p in ("fit", "valid", "test")],
            "ids": {p: parts[p]["ordered_ids_sha256"] for p in ("fit", "valid", "test")},
            "metric": metric, "scores": scores, "units": analysis["units"], "paired": interval,
        }
        if key in ("concrete", "mixtures"):
            records[key]["history"] = {p: analysis["slices"].get(p, {}).get("rows", 0)
                                       for p in ("fit", "valid", "new")}
    return records


def cover_costs(cycle, page):
    """Keep seed-level measurements behind the selected dashboard view."""
    costs = {}
    for engine in ("native", "tree"):
        rows = paired_runs(cycle["main"]["cover"], engine)
        if any(r["probe"]["outside_tolerance"] or r["probe"]["decisions_changed"] for r in rows):
            raise ValueError(f"Check the serving path: {engine}")
        measures = {
            "cpu": [sum(r["fit"]["cpu_s"].values()) for r in rows],
            "train": [r["fit"]["peak_rss_bytes"] / 2**20 for r in rows],
            "batch": [r["serving"]["batch_ns"][1] / 1000 for r in rows],
        }
        chart = page["results"]["cover"][engine]
        if any(not isclose(median(vals), chart[key]) for key, vals in measures.items()):
            raise ValueError(f"Unmatched Forest Cover costs: {engine}")
        costs[engine] = dict(fit_cpu_s=measures["cpu"], fit_rss_mib=measures["train"],
                             batch64_p95_us=measures["batch"])
    return costs


def main(checkout):
    with ThreadPoolExecutor(max_workers=4) as pool:
        files = dict(zip(PINS, pool.map(lambda name: read(name, checkout), PINS), strict=True))
    original, sensitivity = files["results.json"], files["sensitivity.json"]
    raw = (ROOT / "docs/profiles.json").read_bytes()
    profiles = {p["id"]: p for p in json.loads(raw)}
    if sha256(raw).hexdigest() != "260d2698139324537d4cf7d5b81667c1847413270818a87bd769d3d1d4609398":
        raise ValueError("Profiles differ from the TabRivet protocol")
    splits = split_records(original, sensitivity, profiles)
    passes = {}
    for page in files["progress.json"]["passes"]:
        label = page["id"]
        cycle = files[f"cycles/{label}.json"]
        counts = check_pass(original, cycle)
        if cycle["manifest"]["revision"] != page["revision"] or sum(counts.values()) != page["fits"]:
            raise ValueError(f"Wrong pass: {label}")
        wall = {}
        for engine in ("native", "tree"):
            rows = paired_runs(cycle["main"]["cover"], engine)
            wall[engine] = [r["fit"]["wall_s"] for r in rows]
            chart = page["results"]["cover"][engine]
            if (median(wall[engine]) != chart["fit"]
                    or not isclose(mean(splits["cover"]["scores"][engine]), chart["score"])):
                raise ValueError(f"Dashboard mismatch: {label} {engine}")
        passes[label] = {"revision": page["revision"], "matched": counts, "cover_fit_s": wall}
        if label == "006":
            passes[label]["cover_costs"] = cover_costs(cycle, page)
            linear, = (r for r in cycle["main"]["cover"]["runs"] if r["engine"] == "linear")
            passes[label]["cover_ridge_probe"] = linear["probe"]
    print(json.dumps({"revision": REVISION, "pins": PINS, "profile_sha256": sha256(raw).hexdigest(),
                      "main_splits": len(original["main"]), "followup_splits": len(original["followup"]),
                      "seeds": SEEDS, "draws": sensitivity["draws"], "splits": splits, "passes": passes},
                     indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkout", type=Path, help="Use a local TabRivet checkout instead of GitHub")
    main(parser.parse_args().checkout)
