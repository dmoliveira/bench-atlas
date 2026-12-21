"""Build the manuscript's numerical exhibits from public, aggregate evidence."""

import csv
import hashlib
import json
from pathlib import Path
from statistics import median


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = HERE / "build"
OUT = BUILD / "generated"
EVIDENCE = HERE / "evidence"
BASE = "https://github.com/dmoliveira/bench-atlas/tree/"
VERSION = "0.2.0"


def load(name):
    return json.loads((ROOT / "docs" / f"{name}.json").read_text(encoding="utf-8"))


def indexed(rows):
    result = {r["id"]: r for r in rows}
    if len(result) != len(rows):
        raise ValueError("Duplicate workload ID")
    return result


def table(name, columns, headings, rows, caption, size="small"):
    lines = [r"\begin{table}[htbp]", r"\centering", "\\" + size,
             rf"\caption{{{caption}}}\label{{tab:{name}}}",
             r"\medskip", r"\begin{tabular}{@{}" + columns + r"@{}}", r"\toprule",
             " & ".join(headings) + r" \\", r"\midrule"]
    for row in rows:
        if len(row) != len(headings):
            raise ValueError(f"Wrong number of columns in {name}")
        lines.append(" & ".join(map(str, row)) + r" \\")
    lines.extend([r"\bottomrule", r"\end{tabular}", r"\end{table}"])
    (OUT / f"{name}.tex").write_text("\n".join(lines) + "\n", encoding="utf-8")


def solver_comparison(v9):
    def scientific(value):
        mantissa, exponent = f"{value:.3e}".split("e")
        return rf"${mantissa} \times 10^{{{int(exponent)}}}$"

    first = v9["first_screen"]
    if ((first["ids"], first["cases"]) != (35, 70)
            or sorted(first["changed"]) != [f"energy fold{k}" for k in range(1, 6)] + ["m5"]):
        raise ValueError("Review the account of the first Rust comparison")
    rows = []
    for k in range(1, 6):
        fold = v9["energy"][f"fold{k}"]
        train, features, test = fold["shape"]
        gaps = fold["ridge_errors"]
        scores = {}
        for engine in ("baseline", "rust", "sklearn"):
            metrics = fold["quality"][engine]
            scores[engine] = (metrics["heating"] + metrics["cooling"]) / 2
            if abs(metrics["score"] - scores[engine]) > 1e-12:
                raise ValueError(f"Unexpected Energy score for {engine} on fold {k}")
        old, new = scores["baseline"], scores["rust"]
        if (features != 8 or train + test != 768
                or (gaps["baseline"] > 1e-8) != (k == 3) or max(gaps["rust"], gaps["sklearn"]) > 1e-8
                or (round(old, 6) != round(new, 6)) != (k == 3)):
            raise ValueError(f"Check the Energy comparison on fold {k}")
        rows.append([k, test, f"{old:.6f}", f"{new:.6f}", scientific(gaps["baseline"]), scientific(gaps["rust"])])
    if rows[2][1:4] != [128, "1.834645", "1.835323"] or sum(row[1] for row in rows) != 768:
        raise ValueError("Check the opening example against the saved folds")
    table("energy", "rrrrrr", ["Fold", "Test", "Old RMSE", "New RMSE", "Old gap", "New gap"], rows,
          "Energy Efficiency: predicting the simulated loads (RMSE) and matching "
          "the numerical reference (gap). Test gives the number of held-out designs. "
          "Only the old solver on fold 3 exceeded the tolerance of $10^{-8}$.")


def catalogue(datasets, profiles, rust, python, cache, v9):
    public = {i for i, d in datasets.items() if d["native"]}
    received = set(cache["public_pin"]) | set(cache["local_receipt"])
    missing = set(cache["cache_miss"])
    models = rust.keys() | python.keys()
    matches = {
        "prepared": "Revision, ordered CSVs and source IDs; groups for HAR",
        "source": "Revision and all pinned source files only",
        "id_only": "Competition ID only; no public file pin",
    }
    cases = {i: n for k in matches for i, n in v9[k].items()}
    if (set(cache["public_pin"]) != public - missing
            or set(cache["local_receipt"]) != datasets.keys() - public - missing
            or received | missing != datasets.keys() or received & missing
            or set(v9["prepared"]) != profiles.keys() or set(v9["source"]) - public
            or set(v9["id_only"]) - set(cache["local_receipt"])
            or len(cases) != 36 or [sum(v9[k].values()) for k in matches] != [27, 37, 7]):
        raise ValueError("Check the dated cache and v9 crosswalk against this catalogue")
    table("reuse", "lrr", ["Evidence checked", "IDs", "Cases"],
          [[label, len(v9[k]), sum(v9[k].values())] for k, label in matches.items()],
          "What could be matched between Bench Atlas and the v9 Rust study? "
          "Each case appears once, under the strongest match available.")
    groups = json.loads((ROOT / "assets/bench-atlas/islands.json").read_text())
    group_for = {i: g["name"] for g in groups for i in g["ids"]}
    if set(group_for) != datasets.keys() or sum(len(g["ids"]) for g in groups) != len(datasets):
        raise ValueError("Subject groups must partition the catalogue")
    counts = []
    for group in groups + [{"name": "All subjects", "ids": list(datasets)}]:
        ids = set(group["ids"])
        counts.append([group["name"].replace("&", r"\&"), len(ids),
                       *(len(ids & s) for s in (public, received, profiles.keys(), models, cases.keys()))])
    table("coverage", "lrrrrrr",
          ["Subject", "Listed", "Pins", "Cached", "Splits", "Fitted", "v9"], counts,
          "Coverage by subject, 21 December 2026. Each column counts distinct workloads. "
          "The last column refers to a separate GitHub study.")

    sizes = {i: sum(f["bytes"] for f in datasets[i]["native"]["files"].values()) for i in public}
    matrix = []
    with (BUILD / "catalogue.tsv").open("w", newline="", encoding="utf-8") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["id", "workload", "subject", "domain", "task", "edition", "access",
                         "pinned_bytes", "cache_check", "sample_recipe", "protocol", "metric", "split_profile",
                         "python_reference", "rust_baselines", "v9_cases", "v9_match", "source", "reading", "report"])
        for i, d in datasets.items():
            name = {"amazon": "Amazon / All Beauty", "click": "Criteo / one shard",
                    "taxi": "NYC Taxi / Jan 2024", "har": "UCI HAR",
                    "santander": "Santander", "credit": "Home Credit"}.get(i, d["name"])
            access = "P" if i in public else "K" if d["download"].get("competition") else "L"
            status = next(k for k in ("cache_miss", "public_pin", "local_receipt") if i in cache[k])
            native = d["native"] or {}
            source = d["source"].replace("#", r"\#").replace("_", r"\_")
            report = f"{BASE}{cache['revision']}/docs/datasets/{i}"
            fits = ("P" if i in python else "") + ("R" if i in rust else "")
            matrix.append([rf"\href{{{report}}}{{\texttt{{{i}}}}}",
                           rf"\href{{{source}}}{{{name}}}", access, f"{sizes[i] / 2**20:,.2f}" if i in public else "--",
                           "yes" if i in received else "no", "yes" if i in profiles else "--",
                           fits or "--", cases.get(i, "--")])
            writer.writerow([i, name, group_for[i], d["domain"], d["task"], native.get("revision", ""),
                             d["download"]["access"], sizes.get(i, ""), status, "sample" in native,
                             d["protocol"], d["metric"], i in profiles, i in python,
                             len(rust[i]["models"]) if i in rust else 0, cases.get(i, 0),
                             next((k for k in matches if i in v9[k]), ""), d["source"], d["research"]["url"], report])
    for part, rows in enumerate((matrix[:25], matrix[25:]), 1):
        table(f"index{part}", "llcrcccr", ["ID", "Source", "Route", "MiB", "Cached", "Split", "Fit", "v9"],
              rows, f"Workloads in acquisition order, part {part} of 2. "
              "IDs link to frozen reports; source names link to providers.")
    return sizes


def sensitivity(rust):
    rows = []
    count = 0
    for check in load("text-crosscheck")["results"]:
        i = check["id"]
        models = {model["model"]: model for model in rust[i]["models"]}
        for ref in check["models"]:
            raw = ref["view"] == "unfiltered"
            model = models[ref["model"]]
            view = model["unfiltered"] if raw else model
            subset = view["sensitivity"]
            if (view["predictions_sha256"] != ref["predictions_sha256"]
                    or subset["ids_sha256"] != check["sensitivity_ids_sha256"]
                    or view["rows"] != check["test_rows"] or subset["rows"] != check["sensitivity_rows"]):
                raise ValueError(f"Check text predictions: {i}, {ref['model']}")
            count += view["rows"]
            field = "accuracy" if i == "imdb" else "macro_f1"
            setting = "IMDb" if i == "imdb" else ("News, original" if raw else "News, cleaned")
            rows.append([setting, ref["model"], f"{view[field]:.6f}", f"{subset[field]:.6f}"])
    if count != 105128:
        raise ValueError("Unexpected text prediction count")
    table("sensitivity", "llrr", ["Input", "Model", "Full", "Subset"], rows,
          "Rescoring fixed predictions. IMDb accuracy excludes training matches in the subset. "
          "Newsgroups macro-F1 uses the same nonblank subset for both input versions.")


def results(datasets, profiles, rust, comparisons, replay):
    ref = []
    for row in comparisons:
        a, b = row["reference"], row["observed"]
        i = a["id"]
        p = profiles[i]
        if (datasets[i]["result"] != a or a["id"] != b["id"]
                or any(p["reference_check"]["reference_csv_sha256"][s] != row[s + "_csv_sha256"]
                       for s in ("train", "test"))):
            raise ValueError(f"Check reference identity: {i}")
        ref.append([i, f'{a["train"]:,}', f'{a["test"]:,}', p["test_rows_matching_training"],
                    a["metric"], f'{a["score"]:,.6f}', f'{b["score"]:,.6f}'])
    table("reference", "lrrrlrr", ["ID", "Train", "Test", "Matches", "Metric", "Linux", "macOS"],
          ref, "Python reference scores. Matches count test rows also present in training "
          "after projection, including the target, in the audited Mac split.")

    rows = []
    for i, record in rust.items():
        for model in record["models"]:
            label = model["model"].replace("α", r"$\alpha$")
            rows.append([i, label, record["metric"], f'{model["score"]:.6f}'])
    table("rust", "lllr", ["ID", "Model or initialisation", "Metric", "Score"], rows,
          "Native Rust baselines. Digits reports mean adjusted Rand index (ARI) over "
          "seeds. Other entries use the full prescribed test set.")

    times = replay["rounds"]
    order = sorted(rust)
    if (len(times) != 5 or replay["warmups"] != 1 or replay["rayon_threads"] != 1
            or any(list(indexed(run)) != order[k:] + order[:k] for k, run in enumerate(times))):
        raise ValueError("Incomplete replay")
    totals = [sum(t["wall_ns"] for t in run) / 1e9 for run in times]
    summaries = []
    for i in sorted(rust):
        trials = [indexed(run)[i] for run in times]
        seconds = [t["wall_ns"] / 1e9 for t in trials]
        rss = [t["peak_bytes"] / 2**20 for t in trials]
        summaries.append([i, len(rust[i]["models"]), f"{median(seconds):.3f}",
                          f"{min(seconds):.3f}--{max(seconds):.3f}", f"{median(rss):.1f}",
                          f"{min(rss):.1f}--{max(rss):.1f}"])
    table("replay", "lrrrrr", ["ID", "Baselines", "Time (s)", "Range (s)", "RSS (MiB)", "Range (MiB)"],
          summaries, "Cost of one checked replay from cache. Medians and observed ranges "
          "over five fresh processes per workload. RSS is peak resident set size.")
    return totals


def figures(sizes, digits):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.ticker import PercentFormatter

    plt.rcParams.update({"font.size": 10, "text.color": "#122e40", "axes.labelcolor": "#122e40",
                         "axes.spines.top": False, "axes.spines.right": False,
                         "pdf.fonttype": 42, "svg.hashsalt": "atlas", "svg.fonttype": "none"})

    def save(fig, name):
        fig.savefig(OUT / f"{name}.pdf", metadata={"CreationDate": None})
        fig.savefig(BUILD / f"{name}.svg", metadata={"Date": None})
        plt.close(fig)

    fig, ax = plt.subplots(figsize=(6.3, 2.75), layout="constrained")
    sizes_sorted = sorted(sizes.values())
    x = [n / 2**20 for n in sizes_sorted]
    y = [100 * (i + 1) / len(x) for i in range(len(x))]
    volume = [100 * sum(sizes_sorted[:i+1]) / sum(sizes_sorted) for i in range(len(x))]
    ax.set_xscale("log")
    ax.set_xticks([0.01, 0.1, 1, 10, 128, 1024, 10240],
                  ["0.01", "0.1", "1", "10", "128", "1,024", "10,240"])
    ax.set_yticks([0, 25, 50, 75, 100])
    ax.yaxis.set_major_formatter(PercentFormatter(decimals=0))
    ax.grid(axis="y", color="#dfe6ea")
    ax.axvline(128, ls=":", color="#394e5b")
    for values, colour, style, text in [(y, "#00665e", "-", "Share of workloads"),
                                       (volume, "#9c431a", "--", "Share of bytes")]:
        ax.step(x, values, where="post", lw=2, ls=style, color=colour, label=text)
    ax.legend(frameon=False, loc="upper left")
    ax.set_xlabel("Maximum transfer per workload (MiB, logarithmic scale)")
    save(fig, "transfer")

    fig, ax = plt.subplots(figsize=(6.3, 2.75), layout="constrained")
    a, b = digits["models"]
    checked = load("digits-crosscheck")["results"]
    for model, ref in zip((a, b), checked, strict=True):
        for run, expected in zip(model["runs"], ref["runs"], strict=True):
            hashes = b"".join(bytes.fromhex(r["cluster_ids_sha256"]) for r in run["restarts"])
            if (model["model"] != ref["init"] or run["seed"] != expected["seed"]
                    or run["winner"] != expected["winner"] or len(hashes) != 4 * 32
                    or hashlib.sha256(hashes).hexdigest() != expected["partitions_sha256"]):
                raise ValueError("Check Digits reference partitions")
    x, y = [], []
    for first, second in zip(a["runs"], b["runs"], strict=True):
        if first["seed"] != second["seed"]:
            raise ValueError("Unpaired Digits seeds")
        left, right = (r["restarts"][r["winner"] - 1] for r in (first, second))
        x.append(right["inertia"] - left["inertia"])
        y.append(left["ari"] - right["ari"])
    for line in (ax.axhline, ax.axvline):
        line(0, lw=1, color="#788a94", zorder=0)
    if len(x) != 30 or sum(v * w < 0 for v, w in zip(x, y)) != 20:
        raise ValueError("Check Digits paired rankings")
    for disagree, colour, shape, text in [(True, "#9c431a", "x", "Opposite order"),
                                         (False, "#00665e", "o", "Same order")]:
        keep = [i for i, v in enumerate(x) if (v * y[i] < 0) == disagree]
        ax.scatter([x[i] for i in keep], [y[i] for i in keep], marker=shape, color=colour,
                   s=34, label=f"{text} ({len(keep)})")
    ax.set_xlabel("Inertia reduction: random minus k-means++")
    ax.set_ylabel("ARI: k-means++ minus random")
    ax.legend(frameon=False, loc="upper right", fontsize=9)
    save(fig, "digits")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    manifest = load("manifest")
    datasets = indexed(manifest["datasets"])
    profiles = indexed(load("profiles"))
    rust = indexed(load("rust-results"))
    python = indexed(load("results"))
    comparisons = load("reproduction-macos-arm64")
    cache, v9, replay = (json.loads((EVIDENCE / f"{f}.json").read_text())
                         for f in ("cache", "v9", "replay"))
    solver_comparison(v9)
    sizes = catalogue(datasets, profiles, rust, python, cache, v9)
    sensitivity(rust)
    totals = results(datasets, profiles, rust, comparisons, replay)
    # Guard prose tied to the paper snapshot, including dates and denominators.
    facts = (len(datasets), len({d["domain"] for d in datasets.values()}),
             len({d["task"] for d in datasets.values()}), len(sizes), sum(sizes.values()),
             len(cache["public_pin"]), len(cache["local_receipt"]), len(profiles),
             len(python), len(rust), len(rust.keys() | python.keys()),
             sum(len(r["models"]) for r in rust.values()),
             sum(r["delta"] == 0 for r in comparisons),
             sum(p.get("reference_check", {}).get("cells", 0) for p in profiles.values()))
    if (facts != (50, 27, 30, 41, 53039985766, 37, 8, 12, 9, 5, 13, 14, 5, 97130394)
            or sum(p["rows"] for p in profiles.values()) != 1199793
            or cache["revision"] != replay["revision"] or cache["date_utc"] != replay["date_utc"]):
        raise ValueError(f"Review manuscript claims before updating the evidence: {facts}")
    under = [s for s in sizes.values() if s <= 128 * 2**20]
    numbers = {"DraftVersion": VERSION, "UnderLimit": len(under), "UnderBytes": f"{sum(under):,}",
               "RustMiB": f"{sum(sizes[i] for i in rust) / 2**20:.2f}",
               "FittedMiB": f"{sum(sizes[i] for i in rust.keys() | python.keys()) / 2**20:.2f}",
               "LargeShare": f"{100 * sum(sorted(sizes.values())[-6:]) / sum(sizes.values()):.2f}",
               "MedianRound": f"{median(totals):.2f}", "FastRound": f"{min(totals):.2f}",
               "SlowRound": f"{max(totals):.2f}"}
    (OUT / "numbers.tex").write_text("".join(r"\newcommand{\%s}{%s}" % pair + "\n"
                                             for pair in numbers.items()))
    figures(sizes, rust["digits"])


if __name__ == "__main__":
    main()
