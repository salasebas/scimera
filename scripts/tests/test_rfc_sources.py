from __future__ import annotations

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

from check_rfc_traceability import candidate_sources, candidates_path  # noqa: E402
import rfc_sources  # noqa: E402


TEXT = """\
Abstract

   Front matter.

Table of Contents

   1. Rules ...........................2

1.  Rules

   A provider MUST answer and SHALL
   NOT wait.  It must not guess.  This is NOT
   RECOMMENDED.

Author                    Standards Track                 [Page 1]
\f
RFC 7642                       Rules                September 2015


1.1.  Example

{
  "note": "Clients MAY retry"
}

2.  References

2.1.  Normative References

   [RFC2119]  Bradner, S., "Key words", RFC 2119.
   [BCP195]   Best Current Practice 195.

2.2.  Informative References

   [RFC7231]  Fielding, R., "HTTP", RFC 7231.

Appendix A.  Notes

   Clients SHOULD read this.

Acknowledgements

   Thanks.
"""


class ParseTextTests(unittest.TestCase):
    def test_parts_keywords_and_references_follow_the_published_lines(self) -> None:
        parts, references = rfc_sources.parse_text(TEXT)
        lines = TEXT.split("\n")
        self.assertEqual(
            list(parts),
            ["section-1", "section-1.1", "section-2", "section-2.1", "section-2.2", "appendix-A"],
        )
        self.assertEqual(references, ["RFC2119", "BCP195"])
        self.assertEqual(
            {name: [word for _, word in part["keywords"]] for name, part in parts.items()},
            {
                "section-1": ["MUST", "SHALL NOT", "NOT RECOMMENDED"],
                "section-1.1": ["MAY"],
                "section-2": [],
                "section-2.1": [],
                "section-2.2": [],
                "appendix-A": ["SHOULD"],
            },
        )
        for part in parts.values():
            for number, keyword in part["keywords"]:
                self.assertIn(keyword.split()[0], lines[number - 1])
                self.assertTrue(part["start"] <= number <= part["end"])

    def test_keyword_outside_a_numbered_part_is_not_dropped(self) -> None:
        with self.assertRaisesRegex(ValueError, "keyword outside a numbered part"):
            rfc_sources.parse_text(TEXT.replace("Front matter", "Clients MUST read"))


class CatalogTests(unittest.TestCase):
    def setUp(self) -> None:
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.official = self.root / "official"
        self.official.mkdir()
        (self.root / "docs" / "rfcs").mkdir(parents=True)
        for rfc in rfc_sources.RFC_IDS:
            (self.official / f"rfc{rfc}.txt").write_text(TEXT, encoding="utf-8")
            (self.official / f"rfc{rfc}.json").write_text(
                json.dumps({"doc_id": f"RFC{rfc}", "updated_by": ["RFC9865"]}),
                encoding="utf-8",
            )
        self.write_errata("Reported")
        self.assertEqual(self.run_script("--write").returncode, 0)

    def write_errata(self, *statuses: str) -> None:
        rows = [
            {"doc-id": "RFC7643", "errata_id": "8924", "errata_status_code": status}
            for status in statuses
        ]
        (self.official / "errata.json").write_text(json.dumps(rows), encoding="utf-8")

    def run_script(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [
                sys.executable,
                str(SCRIPTS / "rfc_sources.py"),
                str(self.official),
                "--root",
                str(self.root),
                *args,
            ],
            capture_output=True,
            text=True,
        )

    def test_unchanged_official_files_match(self) -> None:
        self.assertEqual(self.run_script().returncode, 0)

    def test_reports_an_erratum_status_change(self) -> None:
        self.write_errata("Held for Document Update")
        result = self.run_script()
        self.assertEqual(result.returncode, 1)
        self.assertIn("official/rfc7643.json", result.stderr)
        self.assertIn('-    "8924": "reported"', result.stderr)
        self.assertIn('+    "8924": "held-for-document-update"', result.stderr)

    def test_reports_a_catalog_that_dropped_a_keyword(self) -> None:
        path = rfc_sources.catalog_path(self.root, 7644)
        path.write_text(
            path.read_text(encoding="utf-8").replace(', "MUST"', ', "MAY"'),
            encoding="utf-8",
        )
        self.assertEqual(self.run_script().returncode, 1)

    def test_duplicate_or_unknown_errata_fail(self) -> None:
        for statuses, expected in (
            (("Reported", "Verified"), "duplicate RFC7643 EID 8924"),
            (("Withdrawn",), "unknown status"),
        ):
            with self.subTest(statuses=statuses):
                self.write_errata(*statuses)
                result = self.run_script()
                self.assertEqual(result.returncode, 2)
                self.assertIn(expected, result.stderr)


class CheckedInCatalogTests(unittest.TestCase):
    def test_catalogs_pin_the_audited_rfc_texts(self) -> None:
        expected = {
            7643: ("df799c112a3fa5be3c0fe054c08b1f4eb5d07590c4c8343a014c4537bf638ae3", 55, 253),
            7644: ("b9078e016c98b86934a23c80926b74fc8b59885ab2943729ec2493c17488a09b", 62, 295),
        }
        for rfc, (digest, parts, keywords) in expected.items():
            with self.subTest(rfc=rfc):
                path = rfc_sources.catalog_path(rfc_sources.ROOT, rfc)
                catalog = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(catalog["text_sha256"], digest)
                self.assertEqual(len(catalog["parts"]), parts)
                self.assertEqual(
                    sum(len(part["keywords"]) for part in catalog["parts"].values()), keywords
                )

    def test_candidates_keep_every_duty_of_the_baseline_audits(self) -> None:
        payload = candidates_path(rfc_sources.ROOT).read_bytes()
        self.assertEqual(
            {rfc: len(candidate_sources(payload, rfc)) for rfc in (7643, 7644)},
            {7643: 122, 7644: 294},
        )


if __name__ == "__main__":
    unittest.main()
