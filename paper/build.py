"""Compile a self-contained paper, accessible web edition and release bundles."""

import argparse
import base64
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from bs4 import BeautifulSoup
import pypandoc

import generate
from generate import BUILD, HERE, ROOT, VERSION


TAG = f"paper-v{VERSION}"
NAME = f"bench-atlas-{TAG}"
WEB = ROOT / "docs/paper/index.html"
DOWNLOAD = f"https://github.com/dmoliveira/bench-atlas/releases/download/{TAG}/{NAME}"
ALT = {
    "movies": "All 100 fits using 68,000 ratings score worse than the full fit (RMSE 1.03341). "
              "The TabRivet split gives 36 unseen-film ratings and RMSE 1.03761. "
              "Seed 38 gives 32, just as in the full fit, but RMSE rises to 1.03544.",
    "transfer": "At 128 MiB, 28 of 41 workloads fit, accounting for only 1.5% of the bytes. "
                "Six large workloads account for nearly 93% of all bytes.",
    "cover": "Forest Cover median fit times in seconds, passes 001 to 006. "
             "TabRivet: 12.17, 14.24, 18.58, 14.97, 21.71 and 17.81. "
             "XGBoost: 24.65, 38.94, 43.42, 27.72, 33.56 and 31.85.",
    "digits": "Across 30 seeds, k-means++ had higher adjusted Rand index 17 times "
              "and lower inertia 13 times. Only 10 seeds favoured the same method on both axes.",
}


def compile_tex():
    for path in [HERE / "main.tex", HERE / "references.bib", *HERE.glob("sections/*.tex")]:
        dest = BUILD / path.relative_to(HERE)
        dest.parent.mkdir(exist_ok=True)
        shutil.copyfile(path, dest)
    if TAG not in (BUILD / "main.tex").read_text():
        raise ValueError("Update manuscript links for the release tag")
    run = subprocess.run(
        ["latexmk", "-pdf", "-interaction=nonstopmode", "-halt-on-error", "-file-line-error",
         "-no-shell-escape", "-silent", "main.tex"], cwd=BUILD, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120,
        env=dict(os.environ, SOURCE_DATE_EPOCH="1797811200", TZ="UTC"))
    if run.returncode:
        raise RuntimeError(run.stdout[-2500:])
    log = (BUILD / "main.log").read_text(errors="replace")
    issues = re.findall(r"^.*(?:LaTeX Warning|Overfull|undefined references|undefined citations|"
                        r"Missing character|multiply defined|rerunfilecheck Warning).*$", log, re.M)
    issues += re.findall(r"^Warning--.*$", (BUILD / "main.blg").read_text(), re.M)
    if issues:
        raise ValueError("\n".join(issues))
    return dict(re.findall(r"\\newlabel\{([^}]+)\}\{\{([^}]+)\}", (BUILD / "main.aux").read_text()))


def reader(labels):
    # Use the bundled Pandoc rather than a different version found on PATH.
    pandoc = Path(pypandoc.__file__).with_name("files") / "pandoc"
    html = subprocess.check_output(
        [pandoc, "main.tex", "-f", "latex", "-t", "html5", "--standalone", "--wrap=none",
         "--template", HERE / "reader.html", "--toc", "--toc-depth=2", "--shift-heading-level-by=1",
         "--citeproc", "--bibliography=references.bib", "--metadata=link-citations:true",
         "--metadata=reference-section-title:References", "--mathml", "--fail-if-warnings",
         "-V", f"download={DOWNLOAD}", "-V", f"version={VERSION}"], cwd=BUILD, text=True, timeout=45)
    doc = BeautifulSoup(html, "html.parser")
    contact = doc.select_one('a[href^="mailto:"]').parent
    email, code, guide = contact.find_all("a")
    doc.select_one(".byline").append(email)
    doc.footer.extend([code, guide])
    contact.decompose()
    for link in doc.select("a[data-reference]"):
        link.string = labels[link["data-reference"]]
    for heading in doc.select('h2[id^="sec:"]'):
        heading.insert(0, f"Appendix {labels[heading['id']]}. ")
    for table in doc.find_all("table"):
        region = table.parent
        title = f"Table {labels[region['id']]}"
        table.caption.insert(0, f"{title}. ")
        region.attrs.update({"class": "scroll", "tabindex": "0", "role": "region", "aria-label": title})
        for cell in table.select("thead th"):
            cell["scope"] = "col"
        for cell in table.select("tbody tr > td:first-child"):
            cell.name, cell["scope"] = "th", "row"
    for figure in doc.find_all("figure"):
        name = figure["id"].split(":")[1]
        picture = doc.new_tag("picture")
        for suffix, tag, attrs in [("-narrow", "source", {"media": "(max-width: 32rem)"}),
                                   ("", "img", {"alt": ALT[name]})]:
            data = base64.b64encode((BUILD / f"{name}{suffix}.svg").read_bytes()).decode("ascii")
            attrs["srcset" if tag == "source" else "src"] = f"data:image/svg+xml;base64,{data}"
            picture.append(doc.new_tag(tag, **attrs))
        figure.find(["embed", "img"]).replace_with(picture)
        figure.figcaption.insert(0, f"Figure {labels[figure['id']]}. ")
    ids = [node["id"] for node in doc.select("[id]")]
    missing = {link["href"][1:] for link in doc.select('a[href^="#"]')} - set(ids)
    if missing or len(ids) != len(set(ids)) or not labels.keys() <= set(ids):
        raise ValueError(f"Check reader anchors: {missing | (labels.keys() - set(ids))}")
    citations = set(re.findall(r"\\bibcite\{([^}]+)\}", (BUILD / "main.aux").read_text()))
    if (len(doc.select("nav a")) < 10 or not citations
            or {entry["id"] for entry in doc.select(".csl-entry")} != {"ref-" + key for key in citations}
            or len(doc.select('div[id="tab:movies"] tbody tr')) != 3
            or len(doc.select('div[id="tab:energy"] tbody tr')) != 5
            or len(doc.select('div[id="tab:paired"] tbody tr')) != 13
            or len(doc.select('div[id="tab:cover"] tbody tr')) != 2
            or len(doc.select('div[id^="tab:index"] tbody tr')) != 50
            or len(doc.select("figure img[alt]")) != len(ALT) or not doc.find("math")
            or doc.find(["script", "embed"]) or "10.40 seconds" not in doc.get_text(" ", strip=True)):
        raise ValueError("Incomplete HTML article; check tables, figures, math, references and values")
    (BUILD / "main.html").write_text(str(doc), encoding="utf-8")
    return doc


def archive(dest, root, paths):
    # Fixed timestamps and explicit file lists keep builds, caches and local data out.
    with ZipFile(dest, "w") as out:
        for path in sorted(paths):
            entry = ZipInfo(path.relative_to(root).as_posix(), (2026, 12, 21, 0, 0, 0))
            entry.external_attr = 0o100644 << 16
            out.writestr(entry, path.read_bytes(), compress_type=ZIP_DEFLATED)


def package():
    release = BUILD / "release"
    release.mkdir(exist_ok=True)
    files = []
    for source, suffix in [("main.pdf", ".pdf"), ("main.html", ".html"), ("catalogue.tsv", "-catalogue.tsv")]:
        files.append(shutil.copyfile(BUILD / source, release / (NAME + suffix)))
    source = release / f"{NAME}-source.zip"
    tex = [BUILD / f for f in ("main.tex", "references.bib", "main.bbl")]
    tex.extend(BUILD / f.relative_to(HERE) for f in HERE.glob("sections/*.tex"))
    tex.extend(BUILD / "generated" / f for f in (
        "numbers.tex", "energy.tex", "coverage.tex", "reference.tex", "reuse.tex", "replay.tex", "sensitivity.tex",
        "rust.tex", "movies.tex", "paired.tex", "cover.tex", "index1.tex", "index2.tex",
        "movies.pdf", "transfer.pdf", "cover.pdf", "digits.pdf"))
    archive(source, BUILD, tex)
    evidence = release / f"{NAME}-evidence.zip"
    inputs = ["docs/" + key + ".json" for key in (
        "manifest", "profiles", "results", "rust-results", "reproduction-macos-arm64",
        "source-inventories", "text-crosscheck", "digits-crosscheck")]
    inputs += ["BENCHMARKS.md", "assets/bench-atlas/islands.json", "paper/README.md", "paper/generate.py",
               "paper/replay.py", "paper/crosswalk.py", "paper/check_energy.py", "paper/requirements.txt",
               "paper/evidence/cache.json", "paper/evidence/v9.json", "paper/evidence/replay.json",
               "paper/tabrivet.py", "paper/validation.py", "paper/evidence/tabrivet.json", "paper/evidence/validation.json"]
    archive(evidence, ROOT, [ROOT / path for path in inputs])
    sums = "".join(f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n"
                   for f in sorted(files + [source, evidence]))
    (release / "SHA256SUMS").write_text(sums)
    print(f"Release files: {release.relative_to(ROOT)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=["paper", "paper-site", "paper-check", "paper-package"])
    args = parser.parse_args()
    generate.main()
    doc = reader(compile_tex())
    if args.target == "paper-site":
        WEB.parent.mkdir(exist_ok=True)
        shutil.copyfile(BUILD / "main.html", WEB)
    if args.target == "paper-check":
        doc = BeautifulSoup((BUILD / "main.html").read_text(), "html.parser")
        published = BeautifulSoup(WEB.read_text(), "html.parser")
        # FreeType and font metrics can change the SVG bytes across platforms.
        for page in (doc, published):
            for image in page.find_all(["img", "source"]):
                attr = "srcset" if image.name == "source" else "src"
                if not image[attr].startswith("data:image/svg+xml;base64,"):
                    raise ValueError("Reader requires an external image")
                del image[attr]
        if str(doc) != str(published):
            raise ValueError("Reader is stale; run make paper-site and inspect the changes")
    if args.target in ("paper-check", "paper-package"):
        package()
    print(f"{TAG}: paper/build/main.pdf and main.html · {len(doc.find_all('table'))} tables · "
          f"{len(doc.find_all('figure'))} figures · {len(doc.select('.csl-entry'))} references")


if __name__ == "__main__":
    main()
