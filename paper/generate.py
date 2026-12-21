"""Build the manuscript's numerical exhibits from public, aggregate evidence."""

import csv
import hashlib
import json
from pathlib import Path
from math import isclose
from statistics import mean, median

from tabrivet import PINS, REVISION, SEEDS


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = HERE / "build"
OUT = BUILD / "generated"
EVIDENCE = HERE / "evidence"
BASE = "https://github.com/dmoliveira/bench-atlas/tree/"
VERSION = "0.3.0"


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
        raise ValueError("Check the Energy example against the saved folds")
    table("energy", "rrrrrr", ["Fold", "Test", "Old RMSE", "New RMSE", "Old gap", "New gap"], rows,
          "Energy Efficiency: predicting the simulated loads (RMSE) and matching "
          "the numerical reference (gap). Test gives the number of held-out designs. "
          "Only the old solver on fold 3 exceeded the tolerance of $10^{-8}$.")


def ratings_comparison(movies, rust, split):
    by_history = movies["by_history"]
    trials = movies["draws"]
    chosen = trials[42]
    reference = next(m for m in rust["models"] if m["model"] == "Item mean")
    n = split["rows"][2]
    changes = [t["seen_delta_sse"] / t["total_delta_sse"] for t in trials]
    unseen = [t["unseen"] for t in trials]
    if (len(trials) != 100 or split["rows"] != [68000, 12000, 20000]
            or not isclose(movies["full_rmse"], reference["score"], abs_tol=1e-12, rel_tol=0)
            or reference["unseen_item_ratings"] != by_history["unseen_in_both"]["ratings"]
            or sum(g["ratings"] for g in by_history.values()) != n
            or not isclose(sum(g["delta_sse"] for g in by_history.values()), chosen["total_delta_sse"])
            or chosen["seen_delta_sse"] != by_history["seen_in_both"]["delta_sse"]
            or any(t["rmse"] <= movies["full_rmse"] or not isclose(
                n * (t["rmse"]**2 - movies["full_rmse"]**2), t["total_delta_sse"], abs_tol=1e-7)
                   for t in trials)
            or (min(unseen), max(unseen), mean(unseen), unseen[38], unseen[42]) != (32, 46, 38.98, 32, 36)
            or [round(100*x, 1) for x in (min(changes), median(changes), max(changes), changes[42])]
            != [58.3, 93.9, 133.8, 92.8]):
        raise ValueError("Check the MovieLens holdouts and additive error decomposition")
    groups = [("seen_in_both", "Both fits"), ("validation_only", "Full fit only"),
              ("unseen_in_both", "Neither fit")]
    rows = []
    for key, label in groups:
        g = by_history[key]
        rows.append([label, f'{g["films"]:,}', f'{g["ratings"]:,}', f'{g["changed"]:,}',
                     f'{g["delta_sse"]:.3f}', f'{100*g["delta_sse"]/chosen["total_delta_sse"]:.2f}'])
    table("movies", "lrrrrr", ["Film appears in", "Films", "Ratings", "Changed", r"$\Delta$ SSE", "Share (\\%)"],
          rows, "MovieLens, validation seed 42. The Changed column counts predictions that differ. "
          "The change in summed squared error (SSE) is the reduced fit minus the full fit. "
          "Shares use the net increase over all 20,000 ratings.")


def tabrivet_comparison(study, audit, profiles):
    splits, passes = study["splits"], study["passes"]
    if (study["revision"] != REVISION or study["pins"] != PINS or study["seeds"] != SEEDS
            or hashlib.sha256((ROOT / "docs/profiles.json").read_bytes()).hexdigest() != study["profile_sha256"]
            or (study["main_splits"], study["followup_splits"], study["draws"]) != (34, 5, 2000)
            or list(passes) != [f"{k:03d}" for k in range(1, 7)]
            or any(p["matched"] != {"main": 196, "followup": 31} for p in passes.values())
            or splits.keys() != profiles.keys() | {"mixtures"}
            or audit["ordered_ids"] != {k: s["ids"] for k, s in splits.items()}
            or audit["concrete"] != {k: splits[k]["history"] for k in ("concrete", "mixtures")}
            or [sum(splits[k]["rows"][i] for k in profiles) for i in range(3)] != [802173, 142009, 255611]):
        raise ValueError("Check the TabRivet study against the reconstructed partitions")
    probe = passes["006"]["cover_ridge_probe"]
    if (probe["decisions_changed"] or probe["outside_tolerance"] != 1
            or round(probe["max_abs"], 8) != 2.25e-6):
        raise ValueError("Review the Forest Cover ridge serving comparison")
    for k, profile in profiles.items():
        fit, valid, test = splits[k]["rows"]
        if fit + valid != profile["train"]["target"]["rows"] or test != profile["test"]["target"]["rows"]:
            raise ValueError(f"Unexpected outer split: {k}")
    labels = {"auc": "AUC", "ap": "AP", "accuracy": "Acc.", "macro_f1": "F1",
              "rmse": "RMSE", "mae": "MAE"}
    if (sum(s["paired"][1] > 0 for s in splits.values()) != 5
            or sum(s["paired"][2] < 0 for s in splits.values()) != 3):
        raise ValueError("Review the signs of the conditional ranges")
    rows = []
    for k, split in splits.items():
        metric = split["metric"]
        low_error = metric in ("mae", "rmse")
        scores = [split["scores"][e] for e in ("native", "tree")]
        a, b = map(mean, scores)
        delta, lo, hi = split["paired"]
        if (any(len(s) != 3 for s in scores) or lo > hi
                or not isclose(b - a if low_error else a - b, delta, abs_tol=1e-10)):
            raise ValueError(f"Unpaired TabRivet results: {k}")
        precision = {"housing": 0, "bike": 2, "concrete": 3, "mixtures": 3}.get(k, 5)
        numbers = [f"{v:,.{precision}f}" for v in (a, b, delta, lo, hi)]
        rows.append([k, labels[metric], f'{split["units"]:,}', *numbers])
    table("paired", "llrrrrrr", ["Split", "Metric", "Units", "TabRivet", "XGBoost", "Gap", "2.5\\%", "97.5\\%"],
          rows, "Test scores averaged over three fits per model. Positive gaps favour TabRivet: "
          "subtract XGBoost for scores and reverse the order for errors. The last two columns "
          "give percentiles of the paired gap over 2,000 resamples of the test units. "
          "Differences precede rounding.", size="footnotesize")
    rows = []
    for engine, title in [("native", "TabRivet"), ("tree", "XGBoost")]:
        current = passes["006"]
        cost = current["cover_costs"][engine]
        wall = current["cover_fit_s"][engine]
        scores = splits["cover"]["scores"][engine]
        rows.append([title, f"{100*mean(scores):.2f}", f"{median(wall):.2f}",
                     f'{median(cost["fit_cpu_s"]):.2f}', f'{median(cost["fit_rss_mib"]):.2f}',
                     f'{median(cost["batch64_p95_us"]):.2f}'])
    table("cover", "lrrrrr", ["Model", r"Acc. (\%)", "Wall (s)", "CPU (s)", "RSS (MiB)", r"p95 ($\mu$s)"],
          rows, "Forest Cover, pass 006. Mean test accuracy and median costs across three seeds. "
          "Wall time, CPU time and peak resident memory refer to the fit process. "
          "The final column times a warm prediction request for 64 rows.")


def catalogue(datasets, profiles, rust, python, cache, v9, splits):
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
          "The last column counts those used in the ninth Scikit-learn in Rust study.")

    sizes = {i: sum(f["bytes"] for f in datasets[i]["native"]["files"].values()) for i in public}
    matrix = []
    with (BUILD / "catalogue.tsv").open("w", newline="", encoding="utf-8") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["id", "workload", "subject", "domain", "task", "edition", "access",
                         "pinned_bytes", "cache_check", "sample_recipe", "protocol", "metric", "split_profile",
                         "python_reference", "rust_baselines", "v9_cases", "v9_match", "source", "reading", "report",
                         "tabrivet_prepared_fit", "tabrivet_prepared_validation", "tabrivet_prepared_test"])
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
                              next((k for k in matches if i in v9[k]), ""), d["source"], d["research"]["url"], report,
                              *(splits[i]["rows"] if i in profiles else ["", "", ""])])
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


def figures(sizes, digits, movies, passes):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.ticker import PercentFormatter

    ink, green, rust = "#122e40", "#00665e", "#9c431a"
    plt.rcParams.update({"font.size": 10, "text.color": ink, "axes.labelcolor": ink,
                         "xtick.color": ink, "ytick.color": ink, "axes.edgecolor": "#70828c",
                         "axes.spines.top": False, "axes.spines.right": False,
                         "pdf.fonttype": 42, "svg.hashsalt": "atlas", "svg.fonttype": "none"})

    def save(fig, name):
        fig.savefig(OUT / f"{name}.pdf", metadata={"CreationDate": None})
        fig.savefig(BUILD / f"{name}.svg", metadata={"Date": None})
        # Reflow the plot inside a smaller canvas rather than shrinking the labels.
        fig.set_size_inches(3.9, 2.85)
        ax = fig.axes[0]
        if name == "cover":
            ax.set_xlim(.5, 8.4)
        elif name == "movies":
            ax.set_ylim(1.033, 1.0388)
            ax.set_xlabel("Ratings for unseen films")
            for note in ax.texts:
                if note.get_text() == "TabRivet split":
                    note.set_position((31.9, 1.03832))
                elif note.get_text() == "Seed 38":
                    note.set_position((32.1, 1.0342))
        elif name == "transfer":
            ax.set_xticks([.01, 1, 128, 10240], ["0.01", "1", "128", "10,240"])
            ax.set_xlabel("Transfer limit (MiB, log scale)")
            ax.legend(frameon=False, loc="upper left", fontsize=8.5)
        elif name == "digits":
            ax.set_xlabel("Inertia: random − k-means++")
            ax.set_ylabel("ARI: k-means++ − random")
            ax.legend(frameon=False, loc="upper right", fontsize=8)
        fig.savefig(BUILD / f"{name}-narrow.svg", metadata={"Date": None})
        plt.close(fig)

    fig, ax = plt.subplots(figsize=(6.3, 2.45), layout="constrained")
    trials = movies["draws"]
    ax.set_axisbelow(True)
    ax.grid(axis="y", color="#dfe6ea")
    ax.set(xticks=range(32, 47, 2), xlim=(31.5, 46.7), ylim=(1.0331, 1.03835),
           yticks=[1.034, 1.035, 1.036, 1.037, 1.038],
           xlabel="Test ratings for films absent from the fit", ylabel="RMSE (rating points)")
    ax.scatter([t["unseen"] for t in trials], [t["rmse"] for t in trials],
               color=green, s=22, alpha=.7, edgecolors="white", linewidths=.4)
    ax.axhline(movies["full_rmse"], color=ink, lw=1, linestyle="--")
    ax.scatter([32], [movies["full_rmse"]], color=ink, marker="s", s=38, zorder=4)
    ax.text(32.45, movies["full_rmse"]+.00012, "All 80,000 training ratings", color=ink, fontsize=9)
    chosen = trials[42]
    ax.scatter(chosen["unseen"], chosen["rmse"], color=rust, edgecolors="white", marker="D", s=65, zorder=4)
    ax.annotate("TabRivet split", xy=(chosen["unseen"], chosen["rmse"]), xytext=(31.95, 1.0378),
                arrowprops={"arrowstyle": "-", "color": rust, "shrinkB": 6}, color=rust, weight="bold", fontsize=9)
    ax.annotate("Seed 38", xy=(trials[38]["unseen"], trials[38]["rmse"]), xytext=(32.3, 1.03435),
                arrowprops={"arrowstyle": "-", "color": green}, color=green, fontsize=9)
    save(fig, "movies")

    fig, ax = plt.subplots(figsize=(6.3, 2.7), layout="constrained")
    ax.set_axisbelow(True)
    ax.grid(axis="y", color="#dfe6ea")
    ax.set(xlim=(.55, 7.2), ylim=(0, 49), xticks=range(1, 7), xticklabels=list(passes),
           xlabel="Recorded pass", ylabel="Fit wall time (seconds)")
    for engine, name, marker, color, offset in [("native", "TabRivet", "o", green, -.09),
                                                 ("tree", "XGBoost", "D", rust, .09)]:
        values = [p["cover_fit_s"][engine] for p in passes.values()]
        x = [i + offset for i in range(1, 7)]
        y = [median(v) for v in values]
        ax.errorbar(x, y, yerr=[[m - min(v) for v, m in zip(values, y)],
                                [max(v) - m for v, m in zip(values, y)]],
                    fmt=marker, color=color, capsize=3, lw=1.4, ms=6, markeredgewidth=1.2)
        ax.annotate(name, (x[-1], y[-1]), xytext=(8, 0), textcoords="offset points",
                    color=color, va="center", fontsize=9, weight="bold")
    save(fig, "cover")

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
    ax.minorticks_off()
    below = sum(n <= 128 for n in x)
    ax.scatter([128, 128], [y[below-1], volume[below-1]], color=[green, rust], zorder=3, s=30)
    ax.text(103, 74, f"{below} of {len(x)}", color=green, ha="right", weight="bold", fontsize=9)
    ax.text(103, 6, f"{volume[below-1]:.2f}% of bytes", color=rust, ha="right", fontsize=9)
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
    cache, v9, replay, study, audit = (json.loads((EVIDENCE / f"{f}.json").read_text())
                                      for f in ("cache", "v9", "replay", "tabrivet", "validation"))
    movies = audit["movies"]
    tabrivet_comparison(study, audit, profiles)
    ratings_comparison(movies, rust["movies"], study["splits"]["movies"])
    solver_comparison(v9)
    sizes = catalogue(datasets, profiles, rust, python, cache, v9, study["splits"])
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
               "FullError": f'{movies["full_rmse"]:.6f}', "ReducedError": f'{movies["draws"][42]["rmse"]:.6f}',
               "ExpectedUnseen": f'{movies["expected_unseen"]:.2f}',
               "KnownShare": f'{100 * movies["draws"][42]["seen_delta_sse"] / movies["draws"][42]["total_delta_sse"]:.1f}',
               "RustMiB": f"{sum(sizes[i] for i in rust) / 2**20:.2f}",
               "FittedMiB": f"{sum(sizes[i] for i in rust.keys() | python.keys()) / 2**20:.2f}",
               "LargeShare": f"{100 * sum(sorted(sizes.values())[-6:]) / sum(sizes.values()):.2f}",
               "MedianRound": f"{median(totals):.2f}", "FastRound": f"{min(totals):.2f}",
               "SlowRound": f"{max(totals):.2f}"}
    (OUT / "numbers.tex").write_text("".join(r"\newcommand{\%s}{%s}" % pair + "\n"
                                             for pair in numbers.items()))
    figures(sizes, rust["digits"], movies, study["passes"])


if __name__ == "__main__":
    main()
