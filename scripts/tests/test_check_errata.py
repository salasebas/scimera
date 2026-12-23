from __future__ import annotations

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "check_errata.py"


class ErrataExportTests(unittest.TestCase):
    def run_export(self, rows: list[dict[str, str]]) -> subprocess.CompletedProcess[str]:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "errata.json"
            path.write_text(json.dumps(rows), encoding="utf-8")
            return subprocess.run(
                [sys.executable, str(SCRIPT), str(path)], capture_output=True, text=True
            )

    def test_detects_changed_removed_and_new_errata(self) -> None:
        result = self.run_export([
            {"doc-id": "RFC7643", "errata_id": "8924", "errata_status_code": "Reported"},
            {"doc-id": "RFC9944", "errata_id": "99999", "errata_status_code": "Reported"},
            {"doc-id": "RFC7644", "errata_id": "9309", "errata_status_code": "Reported"},
        ])
        self.assertEqual(result.returncode, 1)
        self.assertIn("RFC7643 EID 8924: held-for-document-update -> reported", result.stderr)
        self.assertIn("RFC9865 EID 9171: reported -> absent", result.stderr)
        self.assertIn("RFC9944 EID 99999: absent -> reported", result.stderr)
        self.assertNotIn("EID 9309", result.stderr)

    def test_duplicate_report_cannot_overwrite_a_status(self) -> None:
        row = {"doc-id": "RFC7643", "errata_id": "8924", "errata_status_code": "Reported"}
        result = self.run_export([row, dict(row, errata_status_code="Held for Document Update")])
        self.assertEqual(result.returncode, 2)
        self.assertIn("duplicate RFC7643 EID 8924", result.stderr)
