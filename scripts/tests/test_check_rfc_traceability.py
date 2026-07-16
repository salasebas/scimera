from __future__ import annotations

import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "check_rfc_traceability.py"
SPEC = importlib.util.spec_from_file_location("rfc_traceability", SCRIPT)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load checker at {SCRIPT}")
CHECKER = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECKER
SPEC.loader.exec_module(CHECKER)


def record(
    rfc: int,
    *,
    inventory: str = "incomplete",
    errata: str = "not-started",
    implementation_audit: str = "initial",
    independent_review: str = "not-started",
    overall: str = "partial",
    requirement_count: str = "unavailable",
    percentage: str = "unavailable",
) -> str:
    return f"""# RFC {rfc} Traceability

- Standard: `RFC {rfc}`
- Status: `{CHECKER.RFC_STATUS[rfc]}`
- Official URL: https://www.rfc-editor.org/info/rfc{rfc}
- Full text: https://www.rfc-editor.org/rfc/rfc{rfc}.html
- Errata: https://www.rfc-editor.org/errata/rfc{rfc}
- Normative inventory: `{inventory}`
- Errata review: `{errata}`
- Implementation audit: `{implementation_audit}`
- Independent review: `{independent_review}`
- Overall coverage: `{overall}`
- Requirement count: `{requirement_count}`
- Coverage percentage: `{percentage}`

## Normative requirement inventory

Inventory status: `{inventory}`.
"""


def card(
    rfc: int,
    identifier: str,
    *,
    coverage: str = "partial",
    source: str | None = None,
    keyword: str = "MUST",
    level: str = "must",
    implementation: str = "[code](../../src/lib.rs)",
    tests: str = "[tests](../../tests/trace.rs)",
    public_api: str = "[API](../../src/lib.rs)",
    fixtures: str = "none — no wire representation",
    notes: str = "remaining behavior is named",
) -> str:
    source = source or f"https://www.rfc-editor.org/rfc/rfc{rfc}.html#section-1"
    return f"""
### {identifier}

- Source: {source}
- Original keyword: `{keyword}`
- Canonical level: `{level}`
- Applies when: always
- Owner: `crate`
- Enforcement: `validation`
- Coverage: `{coverage}`
- Summary: validate one independently testable behavior
- Public API: {public_api}
- Implementation: {implementation}
- Tests: {tests}
- Fixtures: {fixtures}
- Notes: {notes}
"""


class RepositoryFixture:
    ROLES = {
        7642: "Informational concepts and requirements",
        7643: "Core schema",
        7644: "Protocol",
        9865: "Cursor pagination extension",
        9944: "Device schema extensions",
        9967: "Security Event Token profile",
    }

    def __init__(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.rfc_dir = self.root / "docs" / "rfcs"
        self.rfc_dir.mkdir(parents=True)
        (self.rfc_dir / "README.md").write_text("# Method\n", encoding="utf-8")
        (self.rfc_dir / "TEMPLATE.md").write_text("# Template\n", encoding="utf-8")
        for rfc in CHECKER.RFC_IDS:
            self.write_record(rfc, record(rfc))
        (self.root / "src").mkdir()
        (self.root / "src" / "lib.rs").write_text("// code\n", encoding="utf-8")
        (self.root / "tests").mkdir()
        (self.root / "tests" / "trace.rs").write_text("// test\n", encoding="utf-8")
        (self.root / "fixtures").mkdir()
        (self.root / "fixtures" / "example.json").write_text("{}\n", encoding="utf-8")
        self.sync_dashboard()

    def write_record(self, rfc: int, text: str) -> None:
        (self.rfc_dir / f"rfc{rfc}.md").write_text(text, encoding="utf-8")

    def sync_dashboard(self) -> None:
        lines = [
            "# Coverage",
            "",
            "| RFC | Role | Current implementation view | Normative inventory | Errata review | Independent review | Requirements | Percentage |",
            "|---|---|---|---|---|---|---|---|",
        ]
        for rfc in CHECKER.RFC_IDS:
            metadata = CHECKER.metadata_for(
                (self.rfc_dir / f"rfc{rfc}.md").read_text(encoding="utf-8")
            )
            lines.append(
                f"| [RFC {rfc}](rfc{rfc}.md) | {self.ROLES[rfc]} | "
                f"`{metadata['Overall coverage']}` | `{metadata['Normative inventory']}` | "
                f"`{metadata['Errata review']}` | `{metadata['Independent review']}` | "
                f"{metadata['Requirement count']} | {metadata['Coverage percentage']} |"
            )
        (self.rfc_dir / "coverage.md").write_text("\n".join(lines) + "\n", encoding="utf-8")

    def errors(self) -> list[str]:
        return CHECKER.check_repository(self.root)

    def close(self) -> None:
        self.temp.cleanup()


class RfcTraceabilityTests(unittest.TestCase):
    def setUp(self) -> None:
        self.repo = RepositoryFixture()

    def tearDown(self) -> None:
        self.repo.close()

    def assert_error_contains(self, needle: str) -> None:
        errors = self.repo.errors()
        self.assertTrue(
            any(needle in error for error in errors),
            f"expected error containing {needle!r}; got {errors!r}",
        )

    def test_valid_minimal_incomplete_inventory(self):
        self.assertEqual(self.repo.errors(), [])

    def test_missing_rfc_record(self):
        (self.repo.rfc_dir / "rfc9944.md").unlink()
        self.assert_error_contains("missing RFC record")

    def test_missing_and_duplicate_metadata(self):
        text = record(7642).replace("- Errata review: `not-started`\n", "")
        self.repo.write_record(7642, text)
        self.assert_error_contains("missing metadata field 'Errata review'")

        text = record(7642).replace(
            "- Errata review: `not-started`", "- Errata review: `not-started`\n- Errata review: `complete`"
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("duplicate metadata field 'Errata review'")

    def test_duplicate_requirement_id(self):
        identifier = "rfc7642-1-001"
        self.repo.write_record(7642, record(7642) + card(7642, identifier))
        self.repo.write_record(7643, record(7643) + card(7643, identifier))
        self.assert_error_contains("duplicate requirement ID")

    def test_invalid_audit_enum(self):
        text = record(7642).replace(
            "- Implementation audit: `initial`", "- Implementation audit: `mostly-done`"
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("invalid Implementation audit value")

    def test_partial_card_requires_typed_evidence_links(self):
        text = record(7642) + card(
            7642,
            "rfc7642-1-001",
            implementation="none",
            tests="[wrong category](../../src/lib.rs)",
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("local Implementation link under")
        self.assert_error_contains("local Tests link under")

    def test_partial_missing_and_not_applicable_require_reason(self):
        for coverage in ("partial", "missing", "not-applicable"):
            with self.subTest(coverage=coverage):
                self.repo.write_record(
                    7642,
                    record(7642)
                    + card(7642, "rfc7642-1-001", coverage=coverage, notes="N/A"),
                )
                self.assert_error_contains(f"{coverage} coverage requires a concrete Notes reason")

    def test_incomplete_inventory_rejects_count_and_percentage(self):
        self.repo.write_record(
            7642, record(7642, requirement_count="1", percentage="42%")
        )
        self.assert_error_contains("requirement count must be 'unavailable'")
        self.assert_error_contains("coverage percentage must be 'unavailable'")

    def test_broken_local_link(self):
        (self.repo.rfc_dir / "README.md").write_text(
            "# Method\n\n[missing](does-not-exist.md)\n", encoding="utf-8"
        )
        self.assert_error_contains("broken local link target")

    def test_malformed_card_heading_is_not_ignored(self):
        self.repo.write_record(
            7642, record(7642) + "\n### rfc7642-2-01\n\n- Notes: malformed\n"
        )
        self.assert_error_contains("malformed requirement-card heading")

    def test_duplicate_and_unknown_card_fields_are_rejected(self):
        text = record(7642) + card(7642, "rfc7642-1-001")
        text = text.replace(
            "- Notes: remaining behavior is named",
            "- Notes: remaining behavior is named\n- Notes: duplicate\n- Mystery: value",
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("duplicate field 'Notes'")
        self.assert_error_contains("unknown field 'Mystery'")

    def test_source_requires_exact_official_section_url(self):
        evil = "https://www.rfc-editor.org/rfc/rfc7642.html.evil.invalid/#section-1"
        self.repo.write_record(
            7642, record(7642) + card(7642, "rfc7642-1-001", source=evil)
        )
        self.assert_error_contains("Source must be an exact section/appendix URL")

    def test_complete_inventory_requires_all_audit_gates(self):
        text = record(
            7642,
            inventory="complete",
            requirement_count="1",
            percentage="0.0%",
        ) + card(7642, "rfc7642-1-001")
        self.repo.write_record(7642, text)
        self.assert_error_contains("complete normative inventory requires Errata review: complete")
        self.assert_error_contains("complete normative inventory requires Implementation audit: complete")
        self.assert_error_contains("complete normative inventory requires Independent review: complete")

    def test_complete_inventory_rejects_arbitrary_percentage(self):
        text = record(
            7642,
            inventory="complete",
            errata="complete",
            implementation_audit="complete",
            independent_review="complete",
            requirement_count="1",
            percentage="99%",
        ) + card(7642, "rfc7642-1-001", coverage="complete", notes="none")
        self.repo.write_record(7642, text)
        self.assert_error_contains("Coverage percentage must be calculated as '100.0%'")

    def test_valid_complete_inventory_uses_calculated_percentage(self):
        text = record(
            7642,
            inventory="complete",
            errata="complete",
            implementation_audit="complete",
            independent_review="complete",
            overall="complete",
            requirement_count="1",
            percentage="100.0%",
        ) + card(7642, "rfc7642-1-001", coverage="complete", notes="none")
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_dashboard_must_match_canonical_metadata(self):
        dashboard = self.repo.rfc_dir / "coverage.md"
        text = dashboard.read_text(encoding="utf-8").replace(
            "`partial` | `incomplete`", "`complete` | `complete`", 1
        )
        dashboard.write_text(text, encoding="utf-8")
        self.assert_error_contains("RFC 7642 Overall coverage is 'complete', expected 'partial'")
        self.assert_error_contains("RFC 7642 Normative inventory is 'complete', expected 'incomplete'")

    def test_unstructured_public_percentage_claims_are_rejected(self):
        claims = (
            "42% of RFC 7642 requirements are complete",
            "SCIM support: 42%",
            "Coverage: 42% for RFC 7642",
            "RFC 7642 coverage: 101%",
            "RFC 7642 coverage: 42 %",
            "RFC 7642 coverage: .5%",
        )
        for claim in claims:
            with self.subTest(claim=claim):
                (self.repo.root / "docs" / "support-matrix.md").write_text(
                    f"# Support\n\n{claim}\n", encoding="utf-8"
                )
                self.assert_error_contains("unstructured percentage signs")

    def test_dashboard_rejects_extra_percentage_prose(self):
        dashboard = self.repo.rfc_dir / "coverage.md"
        dashboard.write_text(
            dashboard.read_text(encoding="utf-8") + "\nOverall coverage: 42%\n",
            encoding="utf-8",
        )
        self.assert_error_contains("must exactly match synchronized RFC percentages")

    def test_unstructured_percentage_in_nested_guide_is_rejected(self):
        guide_dir = self.repo.root / "docs" / "guides"
        guide_dir.mkdir()
        (guide_dir / "resources.md").write_text(
            "# Resources\n\nRFC 7642 coverage: 42%\n", encoding="utf-8"
        )
        self.assert_error_contains("unstructured percentage signs")


if __name__ == "__main__":
    unittest.main()
