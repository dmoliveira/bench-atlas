import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import numpy as np
import pandas as pd
import atlas


class TestAtlas(unittest.TestCase):
    def test_cancer(self):
        a, b = atlas.load("cancer")
        self.assertEqual(
            (len(a), len(b), int(a.target.sum() + b.target.sum())), (455, 114, 212)
        )
        self.assertTrue(a.equals(atlas.load("cancer")[0]))
        self.assertGreater(atlas.baseline("cancer", a, b)[1], 0.9)

    def test_ames_fixture(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(atlas, "DATA", Path(tmp)),
        ):
            with self.assertRaises(FileNotFoundError):
                atlas.load("ames")
            d = Path(tmp) / "ames"
            d.mkdir()
            pd.DataFrame(
                dict(
                    Id=range(1460),
                    SalePrice=np.arange(1460) + 70000,
                    Area=range(1460),
                    Type=["A", "B", None, "C"] * 365,
                )
            ).to_csv(d / "train.csv", index=False)
            a, b = atlas.load("ames")
            self.assertNotIn("Id", a)
            self.assertTrue(np.isfinite(atlas.baseline("ames", a, b)[1]))

    def test_reject_corrupt(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(atlas, "DATA", Path(tmp)),
        ):
            (Path(tmp) / "bank.zip").write_bytes(b"bad")
            with self.assertRaises(ValueError):
                atlas.fetch("bank.zip")

    def test_catalogue(self):
        ids = [
            s.split("|")[0]
            for s in (atlas.ROOT / "catalogue.psv").read_text().splitlines()[1:]
        ]
        self.assertEqual(len(set(ids)), 50)
        self.assertEqual(ids[:10], list(atlas.ROWS))
        for r in json.loads((atlas.ROOT / "docs/results.json").read_text()):
            self.assertEqual(r["train"] + r["test"], atlas.ROWS[r["id"]])

    def test_handover(self):
        m = json.loads((atlas.ROOT / "docs/manifest.json").read_text())
        self.assertEqual(
            [r["download"]["rank"] for r in m["datasets"]], list(range(1, 51))
        )
        self.assertEqual(len(m["synthetic"]), 15)
        for r in m["datasets"]:
            d = r["download"]
            self.assertTrue(d["command"].strip() and d["links"] and d["split"])
            self.assertTrue(
                all(
                    u.startswith("https://")
                    for u in [r["source"], d["reference"], *d["links"]]
                )
            )
