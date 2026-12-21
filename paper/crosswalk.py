"""Rebuild the compact v9 overlap record from the author's GitHub study."""

from collections import Counter
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen


REVISION = "80078861dd545602c90263df31d54d1d9f72a147"
SHA256 = "7c37f7c25c96fce7853a3c61e073c51c1a88eaad6de10b6dad453c9f9cd8c68e"
URL = (f"https://raw.githubusercontent.com/dmoliveira/scikit-learn-in-rust/{REVISION}"
       "/docs/research/benchatlas-v9/screen.jsonl")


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


def main():
    with urlopen(URL, timeout=30) as response:
        data = response.read()
    if hashlib.sha256(data).hexdigest() != SHA256:
        raise ValueError("Unexpected v9 recording")
    docs = Path(__file__).resolve().parents[1] / "docs"
    datasets = {d["id"]: d for d in json.loads((docs / "manifest.json").read_text())["datasets"]}
    profiles = {d["id"]: d for d in json.loads((docs / "profiles.json").read_text())}
    counts = {k: Counter() for k in ("prepared", "source", "id_only")}
    for line in data.splitlines()[1:]:  # First record describes the environment.
        case = json.loads(line)
        counts[match(case, datasets, profiles)][case["name"]] += 1
    print(json.dumps({"revision": REVISION, "sha256": SHA256, **counts}, indent=2))


if __name__ == "__main__":
    main()
