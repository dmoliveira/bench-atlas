"""Reconstruct the Energy reference from a local UCI archive, without either Rust build."""

import argparse
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

import numpy as np
from sklearn.model_selection import GroupKFold
from sklearn.preprocessing import StandardScaler


HERE = Path(__file__).resolve().parent


def designs(path):
    manifest = json.loads((HERE.parent / "docs/manifest.json").read_text())
    edition = next(d["native"] for d in manifest["datasets"] if d["id"] == "energy")
    pin = edition["files"]["energy.zip"]
    if path.stat().st_size != pin["bytes"] or sha256(path.read_bytes()).hexdigest() != pin["sha256"]:
        raise ValueError("Expected the pinned UCI Energy Efficiency archive")
    with ZipFile(path) as archive, ZipFile(BytesIO(archive.read("ENB2012_data.xlsx"))) as book:
        sheet = ElementTree.fromstring(book.read("xl/worksheets/sheet1.xml"))
    # The pinned worksheet has one header row and empty trailing rows.
    rows = [r.findall("{*}c/{*}v") for r in sheet.findall(".//{*}sheetData/{*}row")[1:]]
    data = np.array([[float(cell.text) for cell in row] for row in rows if row])
    if data.shape != (768, 10):
        raise ValueError("Expected eight design fields and two loads per design")
    return data[:, :8], data[:, 8:]


def fingerprint(*arrays):
    # The study sent dense arrays to each worker in row-major order.
    return sha256(b"".join(np.asarray(a, dtype="<f8").tobytes() for a in arrays)).hexdigest()


def check(path):
    folds = json.loads((HERE / "evidence/v9.json").read_text())["energy"]
    x, y = designs(path)
    _, groups, counts = np.unique(x[:, :5], axis=0, return_inverse=True, return_counts=True)
    if counts.tolist() != [64] * 12:
        raise ValueError("Unexpected distribution of building shapes")
    for k, (train, test) in enumerate(GroupKFold(5).split(x, groups=groups), 1):
        record = folds[f"fold{k}"]
        scaler = StandardScaler().fit(x[train])
        a, b, q = scaler.transform(x[train]), y[train], scaler.transform(x[test])
        if (np.intersect1d(groups[train], groups[test]).size
                or record["shape"] != [len(train), a.shape[1], len(test)]
                or record["sha256"] != fingerprint(a, b, q)
                or record["truth_sha256"] != fingerprint(y[test])):
            raise ValueError(f"Fold {k}: grouped inputs or targets differ from the recording")

        # At alpha=1, eight extra rows penalise the slopes but not the intercept.
        centre, offset = a.mean(axis=0), b.mean(axis=0)
        design = np.vstack([a - centre, np.eye(8)])
        loads = np.vstack([b - offset, np.zeros((8, 2))])
        coef = np.linalg.lstsq(design, loads, rcond=None)[0]
        predictions = (q - centre) @ coef + offset
        rmse = np.sqrt(np.mean((predictions - y[test]) ** 2, axis=0))
        for engine in ("rust", "sklearn"):
            saved = record["quality"][engine]
            np.testing.assert_allclose(rmse, [saved["heating"], saved["cooling"]],
                                       atol=1e-8, rtol=0, err_msg=f"Fold {k}: {engine}")
        print(f"Fold {k}: {len(test)} designs, {np.unique(groups[test]).size} shapes, "
              f"reference RMSE {rmse[0]:.6f} / {rmse[1]:.6f} (mean {rmse.mean():.6f})")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="Path to the original energy.zip")
    check(parser.parse_args().archive)
