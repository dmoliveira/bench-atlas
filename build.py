import csv, json, sys
from pathlib import Path

root = Path(__file__).resolve().parent
rows = list(
    csv.DictReader((root / "catalogue.psv").read_text().splitlines(), delimiter="|")
)
downloads = json.loads((root / "downloads.json").read_text())
assert set(downloads) == {d["id"] for d in rows}
for i, d in enumerate(rows):
    d["download"] = downloads[d["id"]]
    d["phase"] = "P" + str(i // 10 + 1)
if "--refresh" in sys.argv:
    results = [
        json.loads((root / "out" / d["id"] / "result.json").read_text())
        for d in rows[:10]
        if d["id"] != "ames"
    ]
    (root / "docs/results.json").write_text(json.dumps(results, indent=2) + "\n")
results = json.loads((root / "docs/results.json").read_text())
for d in rows:
    d["result"] = next((r for r in results if r["id"] == d["id"]), None)
(root / "docs/index.html").write_text(
    (root / "site.html")
    .read_text()
    .replace("/*DATA*/", json.dumps(rows, ensure_ascii=False).replace("</", "<\\/"))
)
table = [
    "# Dataset field guide",
    "",
    "P1 has working loaders. P2 through P5 describe planned experiments. Follow each dataset link for terms and attribution.",
    "",
]
for i, d in enumerate(rows):
    if i % 10 == 0:
        table += [
            "## " + d["phase"],
            "",
            "Dataset | Size | Task | Metric | Protocol",
            "---|---|---|---|---",
        ]
    table.append(
        "[{name}]({source}) | {size} | {task} | {metric} | {protocol}".format(**d)
    )
    if i % 10 == 9:
        table.append("")
(root / "DATASETS.md").write_text("\n".join(table))

guide = [
    "# Download and statistics guide",
    "",
    "17 December 2026 · [Catalogue](DATASETS.md) · [Machine-readable details](downloads.json)",
    "",
    "Run from the project root after the [Python setup](README.md). The nine public P1 sources take 118,971,360 bytes to transfer, excluding dependencies. CSVs and extracted files require extra space. P2 through P5 commands obtain source data only. Check provider terms before use.",
    "",
    "## Kaggle setup",
    "",
    "Install the current CLI with `python -m pip install -U kaggle` and use `kaggle auth login` locally. Open each competition link and check access and rules before downloading. All eight unauthenticated file-list checks returned 401. The first command for each competition prints file sizes. The second downloads into its own directory. Private test targets are generally withheld.",
    "",
    "## Reading the numbers",
    "",
    "Measured means the local data was inspected. Header checks establish transfer size only. Other figures come from the linked sources. MB and GB are decimal. Sizes exclude unpacking and caches. Missing cells and repeated rows describe the prepared P1 frames before imputation, including the target. Exact repetitions need not be the same event.",
    "",
]
for d in sorted(rows, key=lambda x: x["download"]["rank"]):
    a = d["download"]
    guide += [
        f"## {a['rank']:02} · {d['phase']} · {d['name']} (`{d['id']}`)",
        "",
        f"[Source]({d['source']}) · [Reference]({a['reference']}) · {a['evidence']}",
        "",
        f"- **Implementation** {a['status']} · Suggested baseline {a['baseline']}",
        "- **Further reading** "
        + " · ".join(
            f"[{url.split('/')[2]} / {url.rstrip('/').split('/')[-1]}]({url})"
            for url in a["links"]
        ),
        f"- **Access** {a['access']} · {a['transfer']}",
        f"- **Split** {a['split']}",
        f"- **Structure** {a['shape']}",
        f"- **Statistics** {a['stat']}",
        f"- **Evaluation** {d['metric']} · {d['protocol']}",
    ]
    if "missing" in a:
        guide += [
            f"- **Prepared data** {a['missing']:,} missing cells and {a['duplicates']:,} repeated rows"
        ]
    if "sha256" in a:
        guide += [f"- **SHA-256** `{a['sha256']}`"]
    guide += [
        "",
        "```" + ("text" if d["id"] in ("mslr", "mvtec", "coco") else "bash"),
        a["command"],
        "```",
        "",
    ]
(root / "DOWNLOADS.md").write_text("\n".join(guide))

queue = sorted(rows, key=lambda d: d["download"]["rank"])
synthetic = list(
    csv.DictReader((root / "synthetic.psv").read_text().splitlines(), delimiter="|")
)
assert len(rows) == 50 and len(synthetic) == 15
assert [d["download"]["rank"] for d in queue] == list(range(1, 51))
(root / "docs/manifest.json").write_text(
    json.dumps(
        {"version": "0.2.1", "datasets": queue, "synthetic": synthetic},
        ensure_ascii=False,
        indent=2,
    )
    + "\n"
)
summary = [
    "# Implementation queue",
    "",
    "Catalogue IDs are stable. Work in rank order within each phase. Skip gated work with a reason and continue.",
    "",
    "Rank | Phase | Dataset | Suggested baseline | State",
    "---:|---|---|---|---",
]
for d in queue:
    a = d["download"]
    summary.append(
        f"{a['rank']} | {d['phase']} | [{d['name']}]({d['source']}) | {a['baseline']} | {a['status']}"
    )
summary += [
    "",
    "## Synthetic specifications",
    "",
    "Use NumPy PCG64 seeds 42, 43 and 44. Start with the smallest safe case. Pre-compute peak bytes for inputs, copies and outputs before scaling. These are planned generators.",
    "",
    "ID | Test | Levels | Generation | Check",
    "---|---|---|---|---",
]
summary += [
    "{id} | {family} | {levels} | {generator} | {validation}".format(**s)
    for s in synthetic
]
(root / "PRIORITIES.md").write_text("\n".join(summary) + "\n")
