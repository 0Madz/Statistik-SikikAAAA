"""Status method counts must come from an actual list_methods JSON payload."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
COUNTER = ROOT / "scripts/count_methods.py"


class MethodCatalogStatusTests(unittest.TestCase):
    def run_counter(self, catalog):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "catalog.json"
            path.write_text(json.dumps(catalog), encoding="utf-8")
            return subprocess.run([sys.executable, str(COUNTER), str(path)], text=True, capture_output=True)

    def test_counts_only_actual_implemented_and_planned_catalog_entries(self):
        result = self.run_counter({"contract":"1.0", "methods":[
            {"id":"general.reg.ols", "status":"implemented"},
            {"id":"general.ttest.one_sample", "status":"planned"},
            {"id":"econ.ts.var", "status":"planned"},
        ]})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("1 implemented; 2 planned", result.stdout)

    def test_rejects_unknown_or_missing_method_status(self):
        for method in ({"id":"m", "status":"in_progress"}, {"id":"m"}):
            with self.subTest(method=method):
                result = self.run_counter({"methods":[method]})
                self.assertEqual(result.returncode, 2)
                self.assertIn("status must be", result.stderr)

    def test_rejects_malformed_catalog_shape(self):
        result = self.run_counter({"catalog":[]})
        self.assertEqual(result.returncode, 2)
        self.assertIn("methods array", result.stderr)

    def test_invalid_status_input_does_not_truncate_generated_status(self):
        status_path = ROOT / "docs/STATUS.md"
        before = status_path.read_bytes()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "invalid.json"
            path.write_text("{not-json", encoding="utf-8")
            result = subprocess.run(
                ["bash", "scripts/status.sh"], cwd=ROOT,
                env={**os.environ, "STATFORGE_CATALOG_JSON": str(path)},
                text=True, capture_output=True,
            )
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(status_path.read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
