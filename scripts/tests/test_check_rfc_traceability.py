from __future__ import annotations

import importlib.util
import json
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
    inventory: str = "not-assessed",
    errata: str = "not-started",
    implementation_audit: str = "initial",
    independent_review: str = "not-started",
    reviewer: str = "unavailable",
    reviewed_at: str = "unavailable",
    affected: str = "unavailable",
    content_digest: str = "unavailable",
    audited_implementation_commit: str = "unavailable",
    overall: str = "partial",
    requirement_count: str = "unavailable",
    percentage: str = "unavailable",
    include_manifest: bool = True,
    manifest_state: str = "non-exhaustive",
    manifest_kind: str = "document",
    manifest_locator: str | None = None,
    manifest_assessment: str = "unassessed",
    manifest_disposition: str = "pending",
    manifest_upstream_status: str = "unassessed",
    manifest_local_treatment: str = "pending",
) -> str:
    manifest_locator = (
        manifest_locator
        or f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    )
    text = f"""# RFC {rfc} Traceability

- Standard: `RFC {rfc}`
- Status: `{CHECKER.RFC_STATUS[rfc]}`
- Official URL: https://www.rfc-editor.org/info/rfc{rfc}
- Full text: https://www.rfc-editor.org/rfc/rfc{rfc}.html
- Errata: https://www.rfc-editor.org/errata/rfc{rfc}
- Source manifest: `{manifest_state}`
- Normative inventory: `{inventory}`
- Errata review: `{errata}`
- Implementation audit: `{implementation_audit}`
- Independent review: `{independent_review}`
- Reviewer: `{reviewer}`
- Reviewed at: `{reviewed_at}`
- Affected RFCs: `{affected}`
- Content digest: `{content_digest}`
- Audited implementation commit: `{audited_implementation_commit}`
- Overall coverage: `{overall}`
- Requirement count: `{requirement_count}`
- Coverage percentage: `{percentage}`
"""
    if include_manifest:
        text += f"""
## Source manifest

This manifest is explicitly non-exhaustive and has not been assessed.

### source-rfc{rfc}-001

- Kind: `{manifest_kind}`
- Locator: {manifest_locator}
- Assessment: `{manifest_assessment}`
- Disposition: `{manifest_disposition}`
- Upstream status: `{manifest_upstream_status}`
- Local treatment: `{manifest_local_treatment}`
- Notes: placeholder document entry pending a literal source inventory
"""
    text += f"""
## Normative requirement inventory

Inventory status: `{inventory}`.
"""
    return text


def candidate_record(rfc: int, **kwargs: object) -> str:
    return record(
        rfc,
        inventory="candidate",
        manifest_assessment="candidate",
        **kwargs,
    )


def add_manifest_entries(text: str, entries: str) -> str:
    return text.replace(
        "\n## Normative requirement inventory",
        entries + "\n## Normative requirement inventory",
        1,
    )


def card(
    rfc: int,
    identifier: str,
    *,
    coverage: str = "partial",
    source: str | None = None,
    keyword: str = "MUST",
    level: str = "must",
    implementation: str = "[`// code`](../../src/lib.rs)",
    tests: str = "[`// test`](../../tests/trace.rs)",
    public_api: str = "[`// code`](../../src/lib.rs)",
    fixtures: str = "none [no-wire-format]: no wire representation is involved",
    evidence_status: str = "active",
    relationships: str = "none [no-cross-rfc]: no cross-RFC relationship applies",
    notes: str = "remaining behavior is named",
    actor: str = "SCIM implementation",
    categories: str = "bcp14",
    source_lines: str | None = None,
) -> str:
    lines = f"- Source lines: `{source_lines}`\n" if source_lines else ""
    source = source or f"https://www.rfc-editor.org/rfc/rfc{rfc}.html#section-1"
    return f"""
### {identifier}

- Source: {source}
{lines}- Original keyword: `{keyword}`
- Canonical level: `{level}`
- Actor: {actor}
- Applies when: always
- Requirement categories: `{categories}`
- Owner: `crate`
- Enforcement: `validation`
- Coverage: `{coverage}`
- Summary: validate one independently testable behavior
- Cross-RFC relationships: {relationships}
- Evidence status: `{evidence_status}`
- Public API: {public_api}
- Implementation: {implementation}
- Tests: {tests}
- Fixtures: {fixtures}
- Notes: {notes}
"""


def source_entry(
    identifier: str,
    *,
    kind: str,
    locator: str,
    upstream_status: str,
    local_treatment: str,
    assessment: str = "candidate",
    disposition: str = "pending",
) -> str:
    return f"""
### {identifier}

- Kind: `{kind}`
- Locator: {locator}
- Assessment: `{assessment}`
- Disposition: `{disposition}`
- Upstream status: `{upstream_status}`
- Local treatment: `{local_treatment}`
- Notes: plan-backed candidate source entry pending independent semantic review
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
        self.root = Path(self.temp.name).resolve()
        self.rfc_dir = self.root / "docs" / "rfcs"
        self.rfc_dir.mkdir(parents=True)
        (self.rfc_dir / "README.md").write_text("# Method\n", encoding="utf-8")
        (self.rfc_dir / "TEMPLATE.md").write_text("# Template\n", encoding="utf-8")
        for rfc in CHECKER.RFC_IDS:
            self.write_record(rfc, record(rfc))
            self.write_catalog(rfc)
        self.write_candidates({})
        (self.root / "src").mkdir()
        (self.root / "src" / "lib.rs").write_text("// code\n", encoding="utf-8")
        (self.root / "tests").mkdir()
        (self.root / "tests" / "trace.rs").write_text("// test\n", encoding="utf-8")
        (self.root / "fixtures").mkdir()
        (self.root / "fixtures" / "example.json").write_text("{}\n", encoding="utf-8")
        self.sync_dashboard()

    def write_record(self, rfc: int, text: str) -> None:
        (self.rfc_dir / f"rfc{rfc}.md").write_text(text, encoding="utf-8")

    def write_candidates(self, duties: dict[str, int], rfc: int = 7642) -> None:
        CHECKER.candidates_path(self.root).write_text(
            json.dumps({str(rfc): {"duties": duties, "other_sections": {}}}), encoding="utf-8"
        )

    def write_catalog(self, rfc: int, **fields: object) -> None:
        catalog = {
            "rfc": rfc,
            "text_sha256": "0" * 64,
            "updated_by": [],
            "normative_references": [],
            "errata": {},
            "parts": {"section-1": {"start": 10, "end": 20, "keywords": [[12, "MUST"]]}},
            **fields,
        }
        path = CHECKER.catalog_path(self.root, rfc)
        path.parent.mkdir(exist_ok=True)
        path.write_text(json.dumps(catalog), encoding="utf-8")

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

    def assert_only_error(self, needle: str) -> None:
        self.repo.sync_dashboard()
        errors = self.repo.errors()
        self.assertEqual(len(errors), 1, errors)
        self.assertIn(needle, errors[0])

    def test_valid_minimal_not_assessed_inventory(self):
        self.assertEqual(self.repo.errors(), [])

    def test_source_manifest_requires_an_entry(self):
        self.repo.write_record(7642, record(7642, include_manifest=False))
        self.assert_error_contains("source manifest must contain at least one entry")

    def test_source_manifest_rejects_duplicate_normalized_locators(self):
        duplicate = """
### source-rfc7642-002

- Kind: `document`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: duplicate locator used to verify fail-closed validation
"""
        self.repo.write_record(7642, add_manifest_entries(record(7642), duplicate))
        self.assert_error_contains("duplicate normalized manifest Locator")

    def test_source_manifest_rejects_duplicate_stable_entry_id(self):
        duplicate = """
### source-rfc7642-001

- Kind: `section`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html#section-1
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: different locator must not make a duplicate stable ID valid
"""
        self.repo.write_record(7642, add_manifest_entries(record(7642), duplicate))
        errors = self.repo.errors()
        self.assertEqual(errors, self.repo.errors())
        self.assertTrue(
            any(
                "duplicate source-manifest ID 'source-rfc7642-001'" in error
                and "first defined in" in error
                for error in errors
            ),
            f"missing actionable duplicate manifest ID error in {errors!r}",
        )

    def test_generic_manifest_provenance_compatibility_matrix(self):
        locators = {
            "document": "https://www.rfc-editor.org/rfc/rfc7642.html",
            "section": (
                "https://www.rfc-editor.org/rfc/rfc7642.html#section-1"
            ),
            "appendix": (
                "https://www.rfc-editor.org/rfc/rfc7642.html#appendix-A"
            ),
            "erratum": "https://www.rfc-editor.org/errata/eid7696",
            "normative-reference": (
                "https://www.rfc-editor.org/rfc/rfc2119.html"
            ),
            "informative-reference": (
                "https://www.rfc-editor.org/rfc/rfc7231.html"
            ),
            "update": (
                "https://www.rfc-editor.org/rfc/"
                "rfc9865.html#section-4"
            ),
        }

        def entry(
            kind: str,
            upstream_status: str,
            local_treatment: str,
            *,
            assessment: str = "candidate",
            disposition: str = "pending",
        ) -> object:
            return CHECKER.SourceManifestEntry(
                identifier="source-rfc7642-999",
                rfc=7642,
                fields={
                    "Kind": kind,
                    "Locator": locators[kind],
                    "Assessment": assessment,
                    "Disposition": disposition,
                    "Upstream status": upstream_status,
                    "Local treatment": local_treatment,
                    "Notes": "test-owned generic provenance compatibility vector",
                },
                source_file=self.repo.rfc_dir / "rfc7642.md",
            )

        for kind in locators:
            with self.subTest(kind=kind, state="wip"):
                self.assertEqual(
                    CHECKER.validate_manifest_entry(
                        entry(kind, "unassessed", "pending"), 7642
                    ),
                    [],
                )

        terminal_vectors = (
            ("document", "base-rfc", "base"),
            ("section", "base-rfc", "base"),
            ("appendix", "base-rfc", "base"),
            ("normative-reference", "incorporated-normative", "boundary"),
            ("informative-reference", "cited-informative", "boundary"),
            ("update", "standards-track-update", "boundary"),
            ("erratum", "verified", "base"),
            (
                "erratum",
                "held-for-document-update",
                "document-update-compatibility",
            ),
            ("erratum", "reported", "reported-hypothesis"),
            ("erratum", "rejected", "rejected-non-change"),
        )
        for kind, upstream_status, local_treatment in terminal_vectors:
            with self.subTest(kind=kind, upstream_status=upstream_status):
                self.assertEqual(
                    CHECKER.validate_manifest_entry(
                        entry(kind, upstream_status, local_treatment), 7642
                    ),
                    [],
                )

        mismatches = (
            ("document", "verified", "base"),
            ("erratum", "base-rfc", "base"),
            ("normative-reference", "standards-track-update", "boundary"),
            (
                "normative-reference",
                "cited-informative",
                "boundary",
            ),
            ("update", "base-rfc", "base"),
        )
        for kind, upstream_status, local_treatment in mismatches:
            with self.subTest(kind=kind, upstream_status=upstream_status):
                errors = CHECKER.validate_manifest_entry(
                    entry(kind, upstream_status, local_treatment), 7642
                )
                self.assertTrue(
                    any(
                        f"Kind {kind!r} does not permit Upstream status "
                        f"{upstream_status!r}" in error
                        for error in errors
                    ),
                    errors,
                )

        wrong_treatment = CHECKER.validate_manifest_entry(
            entry("erratum", "verified", "reported-hypothesis"),
            7642,
        )
        self.assertTrue(
            any(
                "Upstream status 'verified' requires Local treatment 'base'"
                in error
                for error in wrong_treatment
            ),
            wrong_treatment,
        )

        informative_wrong_treatment = CHECKER.validate_manifest_entry(
            entry("informative-reference", "cited-informative", "base"),
            7642,
        )
        self.assertTrue(
            any(
                "Upstream status 'cited-informative' requires Local treatment "
                "'boundary'" in error
                for error in informative_wrong_treatment
            ),
            informative_wrong_treatment,
        )

        reviewed_wip = CHECKER.validate_manifest_entry(
            entry(
                "document",
                "unassessed",
                "pending",
                assessment="reviewed",
                disposition="metadata",
            ),
            7642,
        )
        self.assertTrue(
            any(
                "reviewed Assessment requires non-WIP provenance" in error
                for error in reviewed_wip
            ),
            reviewed_wip,
        )

    def test_fenced_and_commented_record_headings_are_not_live(self):
        hidden_card = card(7642, "rfc7642-1-001")
        text = record(7642) + f"\n```markdown\n{hidden_card}\n```\n<!--\n{hidden_card}\n-->\n"
        self.repo.write_record(7642, text)
        self.assertEqual(self.repo.errors(), [])

        hidden_manifest = """
### source-rfc7642-002

- Kind: `section`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html#section-1
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: hidden source record
"""
        text = (
            record(7642, include_manifest=False)
            + "\n## Source manifest\n\n~~~markdown\n"
            + hidden_manifest
            + "\n~~~\n<!--\n"
            + hidden_manifest
            + "\n-->\n"
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("source manifest must contain at least one entry")

    def test_record_headings_under_the_wrong_parent_are_rejected_and_not_counted(self):
        wrong_parent = (
            record(7642, include_manifest=False)
            + "\n## Other records\n"
            + card(7642, "rfc7642-1-001")
            + """
### source-rfc7642-002

- Kind: `document`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: wrong-parent source record
"""
        )
        self.repo.write_record(7642, wrong_parent)
        errors = self.repo.errors()
        self.assertTrue(
            any(
                "requirement-card heading" in error and "must be under" in error
                for error in errors
            )
        )
        self.assertTrue(
            any(
                "source-manifest heading" in error and "must be under" in error
                for error in errors
            )
        )
        self.assertTrue(any("source manifest must contain" in error for error in errors))
        self.assertFalse(
            any("not-assessed inventory must not contain" in error for error in errors)
        )

    def test_live_scoped_records_are_counted_while_hidden_records_fail_closed(self):
        live_manifest = """
## Source manifest

### source-rfc7642-001

- Kind: `document`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html
- Assessment: `candidate`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: live source record
"""
        live_card = card(7642, "rfc7642-1-001")
        base = candidate_record(7642, include_manifest=False)
        text = base.replace(
            "\n## Normative requirement inventory",
            live_manifest + "\n## Normative requirement inventory",
            1,
        ) + live_card
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

        hidden_only = (
            candidate_record(7642, include_manifest=False)
            .replace(
                "\n## Normative requirement inventory",
                "\n## Source manifest\n\n```\n"
                + live_manifest
                + "\n```\n## Normative requirement inventory",
                1,
            )
            + "```\n"
            + live_card
            + "\n```\n"
        )
        self.repo.write_record(7642, hidden_only)
        errors = self.repo.errors()
        self.assertTrue(any("source manifest must contain" in error for error in errors))

    def test_legacy_records_fail_with_aggregated_actionable_errors(self):
        for rfc in CHECKER.RFC_IDS:
            text = record(rfc)
            for field in (
                "Source manifest",
                "Reviewer",
                "Reviewed at",
                "Content digest",
            ):
                text = "\n".join(
                    line for line in text.splitlines() if not line.startswith(f"- {field}:")
                )
            self.repo.write_record(rfc, text)
        errors = self.repo.errors()
        self.assertEqual(
            sum("missing metadata field 'Source manifest'" in error for error in errors),
            len(CHECKER.RFC_IDS),
        )
        self.assertEqual(
            sum("missing metadata field 'Reviewer'" in error for error in errors),
            len(CHECKER.RFC_IDS),
        )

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
        self.repo.write_record(7642, candidate_record(7642) + card(7642, identifier))
        self.repo.write_record(7643, candidate_record(7643) + card(7643, identifier))
        self.assert_error_contains("duplicate requirement ID")

    def test_card_relationship_names_a_part_that_the_target_rfc_has(self):
        text = candidate_record(7642) + card(
            7642,
            "rfc7642-1-001",
            relationships=(
                "refines | RFC 7643 | "
                "https://www.rfc-editor.org/rfc/rfc7643.html#section-1"
            ),
        )
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

        self.repo.write_record(7642, text.replace("7643.html#section-1", "7643.html#section-2"))
        self.assert_error_contains("rfc7643.html#section-2 is not a cataloged part of its RFC")

    def test_cross_rfc_relationship_requires_matching_exact_locator_and_unique_tuple(self):
        cases = {
            "missing locator": "refines | RFC 7643 |",
            "wrong target locator": (
                "refines | RFC 7643 | "
                "https://www.rfc-editor.org/rfc/rfc7644.html#section-2"
            ),
            "duplicate tuple": (
                "refines | RFC 7643 | "
                "https://www.rfc-editor.org/rfc/rfc7643.html#section-2; "
                "refines | RFC 7643 | "
                "https://www.rfc-editor.org/rfc/rfc7643.html#section-2"
            ),
        }
        expected = {
            "missing locator": "requires an exact matching section/appendix locator",
            "wrong target locator": "requires an exact matching section/appendix locator",
            "duplicate tuple": "duplicate Cross-RFC relationship tuple",
        }
        for name, relationships in cases.items():
            with self.subTest(name=name):
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(
                        7642,
                        "rfc7642-1-001",
                        relationships=relationships,
                    ),
                )
                self.assert_error_contains(expected[name])

    def test_complete_card_rejects_broad_arbitrary_source_and_test_links(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                implementation="[broad source](../../src/lib.rs)",
                tests="[broad tests](../../tests/trace.rs)",
                notes="none",
            ),
        )
        self.assert_error_contains("active Implementation evidence label must contain exactly one backticked anchor")
        self.assert_error_contains("active Tests evidence label must contain exactly one backticked anchor")

    def test_existing_fixture_cannot_count_when_the_active_test_does_not_consume_it(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                fixtures="[`{}`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.assert_only_error("does not consume fixture")

    def test_fixture_path_in_comment_or_plain_string_is_not_a_consumer(self):
        cases = (
            '// include_str!("../fixtures/example.json");\n',
            'const PATH_ONLY: &str = "../fixtures/example.json";\n',
        )
        for test_source in cases:
            with self.subTest(test_source=test_source):
                (self.repo.root / "tests" / "trace.rs").write_text(
                    test_source, encoding="utf-8"
                )
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(
                        7642,
                        "rfc7642-1-001",
                        coverage="complete",
                        tests="[`../fixtures/example.json`](../../tests/trace.rs)",
                        fixtures="[`{}`](../../fixtures/example.json)",
                        notes="none",
                    ),
                )
                self.assert_only_error("does not consume fixture")

    def test_fixture_consumed_outside_exact_tests_locator_does_not_pair(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            "fn linked_test_locator() {}\n"
            'const EXAMPLE: &str = include_str!("../fixtures/example.json");\n',
            encoding="utf-8",
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                tests="[`fn linked_test_locator`](../../tests/trace.rs)",
                fixtures="[`{}`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.assert_only_error("does not consume fixture")

    def test_active_test_and_fixture_pair_is_accepted_when_test_consumes_fixture(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            "const EXAMPLE: &str = include_str!(\n"
            '    "../fixtures/example.json"\n'
            ");\n",
            encoding="utf-8",
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                tests="[`include_str!(`](../../tests/trace.rs)",
                fixtures="[`{}`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_include_bytes_accepts_a_non_utf8_fixture(self):
        fixture = self.repo.root / "fixtures" / "example.json"
        fixture.write_bytes(b"\xff anchor\n")
        (self.repo.root / "tests" / "trace.rs").write_text(
            'const EXAMPLE: &[u8] = include_bytes!("../fixtures/example.json");\n',
            encoding="utf-8",
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                tests="[`include_bytes!`](../../tests/trace.rs)",
                fixtures="[`anchor`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_macro_shaped_text_in_rust_literals_and_nested_comments_is_not_a_consumer(self):
        cases = {
            "normal string": (
                'const DECOY: &str = "include_str!(\\"../fixtures/example.json\\")";\n'
            ),
            "raw string": (
                'const DECOY: &str = r#"include_str!("../fixtures/example.json")"#;\n'
            ),
            "unsupported raw argument": (
                'const DECOY: &str = include_str!(r#"../fixtures/example.json"#);\n'
            ),
            "nested block comment": (
                "/* outer /* include_bytes!(\"../fixtures/example.json\") */ end */\n"
            ),
        }
        for name, source in cases.items():
            with self.subTest(name=name):
                (self.repo.root / "tests" / "trace.rs").write_text(
                    source, encoding="utf-8"
                )
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(
                        7642,
                        "rfc7642-1-001",
                        coverage="complete",
                        tests="[`../fixtures/example.json`](../../tests/trace.rs)",
                        fixtures="[`{}`](../../fixtures/example.json)",
                        notes="none",
                    ),
                )
                self.assert_only_error("does not consume fixture")

    def test_real_include_after_string_comment_markers_remains_a_consumer(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            'const MARKERS: &str = "/* // not comments in a string";\n'
            'const EXAMPLE: &str = include_str!("../fixtures/example.json");\n',
            encoding="utf-8",
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                tests="[`const EXAMPLE`](../../tests/trace.rs)",
                fixtures="[`{}`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_fixture_consumer_iterates_candidates_after_lifetimes_and_char_literals(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            "fn borrowed<'a>(value: &'a str) { let _marker = 'x'; let _ = value; }\n"
            'const OTHER: &str = include_str!("../fixtures/other.json"); '
            'const EXAMPLE: &str = include_str!("../fixtures/example.json");\n',
            encoding="utf-8",
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                tests="[`const EXAMPLE`](../../tests/trace.rs)",
                fixtures="[`{}`](../../fixtures/example.json)",
                notes="none",
            ),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_evidence_status_enum_and_active_coverage_requirement(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                evidence_status="planned",
                notes="none",
            ),
        )
        self.assert_error_contains("complete coverage requires Evidence status active")
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                evidence_status="stale",
            ),
        )
        self.assert_error_contains("invalid Evidence status 'stale'")

    def test_evidence_none_reasons_are_structured_with_code_and_prose(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                public_api="none — no public API",
            ),
        )
        self.assert_error_contains(
            "Public API none value must use 'none [reason-code]: concrete prose'"
        )

    def test_evidence_none_reason_cannot_link_a_file(self):
        for link in (
            "[example](../../fixtures/example.json)",
            "[example [JSON]](../../fixtures/example.json)",
            "[as in [example](../../fixtures/example.json)]",
            "[as in [example](../../fixtures/example.json)](https://example.org)",
            "[![logo](https://example.org/logo.svg)](../../fixtures/example.json)",
        ):
            with self.subTest(link=link):
                fixtures = f"none [no-wire-format]: see {link}"
                self.repo.write_record(
                    7642, candidate_record(7642) + card(7642, "rfc7642-1-001", fixtures=fixtures)
                )
                self.assert_error_contains("Fixtures none value must not link evidence")

    def test_code_span_and_escaped_link_text_do_not_count_as_active_evidence(self):
        cases = {
            "code span": "`[code](../../src/lib.rs)`",
            "escaped opener": r"\[`// code`](../../src/lib.rs)",
        }
        for name, implementation in cases.items():
            with self.subTest(name=name):
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(
                        7642,
                        "rfc7642-1-001",
                        coverage="complete",
                        implementation=implementation,
                        notes="none",
                    ),
                )
                self.assert_error_contains(
                    "Implementation must contain a category-correct local link"
                )

    def test_even_escape_and_continuation_field_links_remain_live(self):
        even_escape = candidate_record(7642) + card(
            7642,
            "rfc7642-1-001",
            coverage="complete",
            implementation=r"\\[`// code`](../../src/lib.rs)",
            notes="none",
        )
        self.repo.write_record(7642, even_escape)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

        continued = (
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                notes="none",
            ).replace(
                "- Implementation: [`// code`](../../src/lib.rs)",
                "- Implementation: evidence continues below\n"
                "  [`// code`](../../src/lib.rs)",
            )
        )
        self.repo.write_record(7642, continued)
        self.assertEqual(self.repo.errors(), [])

    def test_active_evidence_must_quote_one_existing_place(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            "fn moved() {}\nfn twice() {}\nfn twice() {}\n", encoding="utf-8"
        )
        cases = {
            "[`fn gone`](../../tests/trace.rs)": "anchor 'fn gone' occurs 0 times",
            "[`fn twice`](../../tests/trace.rs)": "anchor 'fn twice' occurs 2 times",
            "[`fn moved`](../../tests/trace.rs#L1)": "instead of using a line locator",
            "[prose only](../../tests/trace.rs)": "exactly one backticked anchor",
            "[`fn moved`](../../tests)": "not a directory",
            "[`fn moved`](../../README.md)": "outside the allowed evidence category",
        }
        for tests, expected in cases.items():
            with self.subTest(tests=tests):
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(7642, "rfc7642-1-001", tests=tests),
                )
                self.assert_error_contains(expected)

    def test_active_evidence_survives_unrelated_line_movement(self):
        self.repo.write_record(
            7642, candidate_record(7642) + card(7642, "rfc7642-1-001")
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])
        (self.repo.root / "tests" / "trace.rs").write_text(
            "\n\n// test\n", encoding="utf-8"
        )
        self.assertEqual(self.repo.errors(), [])

    def test_invalid_audit_enum(self):
        text = record(7642).replace(
            "- Implementation audit: `initial`", "- Implementation audit: `mostly-done`"
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("invalid Implementation audit value")

    def test_invalid_normative_inventory_stage(self):
        self.repo.write_record(7642, record(7642, inventory="incomplete"))
        self.assert_error_contains("invalid Normative inventory value 'incomplete'")

    def test_not_assessed_inventory_rejects_requirement_cards(self):
        self.repo.write_record(
            7642, record(7642) + card(7642, "rfc7642-1-001")
        )
        self.assert_error_contains(
            "promote it to candidate before adding the first card"
        )

    def test_partial_card_requires_typed_evidence_links(self):
        text = candidate_record(7642) + card(
            7642,
            "rfc7642-1-001",
            implementation="none",
            tests="[wrong category](../../src/lib.rs)",
        )
        self.repo.write_record(7642, text)
        self.assert_error_contains("partial coverage requires exact active Implementation evidence")
        self.assert_error_contains("partial coverage requires exact active Tests evidence")

    def test_partial_missing_and_not_applicable_require_reason(self):
        for coverage in ("partial", "missing", "not-applicable"):
            with self.subTest(coverage=coverage):
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(7642, "rfc7642-1-001", coverage=coverage, notes="N/A"),
                )
                self.assert_error_contains(f"{coverage} coverage requires a concrete Notes reason")

    def test_incomplete_inventory_rejects_count_and_percentage(self):
        self.repo.write_record(
            7642, record(7642, requirement_count="1", percentage="42%")
        )
        self.assert_error_contains("Requirement count must be 'unavailable'")
        self.assert_error_contains("Coverage percentage must be 'unavailable'")

    def test_broken_local_link(self):
        (self.repo.rfc_dir / "README.md").write_text(
            "# Method\n\n[missing](does-not-exist.md)\n", encoding="utf-8"
        )
        self.assert_error_contains("broken local link target")

    def test_fenced_commented_and_code_span_links_are_not_live_targets(self):
        (self.repo.rfc_dir / "README.md").write_text(
            "# Method\n\n"
            "```\n[missing](does-not-exist.md)\n```\n"
            "<!-- [missing](also-missing.md) -->\n"
            "`[missing](third-missing.md)`\n"
            r"\\[template](TEMPLATE.md)"
            "\n",
            encoding="utf-8",
        )
        self.assertEqual(self.repo.errors(), [])

    def test_live_links_preserve_titles_angle_destinations_and_fragments(self):
        source = self.repo.rfc_dir / "README.md"
        links = CHECKER.local_links(
            source,
            "[title](TEMPLATE.md#L1 \"template title\") "
            "[angle](<TEMPLATE.md#L1>)",
        )
        self.assertEqual(
            links,
            [
                CHECKER.LocalLink(
                    path=(self.repo.rfc_dir / "TEMPLATE.md").resolve(),
                    fragment="L1",
                    label="title",
                ),
                CHECKER.LocalLink(
                    path=(self.repo.rfc_dir / "TEMPLATE.md").resolve(),
                    fragment="L1",
                    label="angle",
                ),
            ],
        )

    def test_malformed_card_heading_is_not_ignored(self):
        self.repo.write_record(
            7642, record(7642) + "\n### rfc7642-2-01\n\n- Notes: malformed\n"
        )
        self.assert_error_contains("malformed requirement-card heading")

    def test_card_level_and_categories_match_the_source_vocabulary(self):
        cases = (
            ({"keyword": "SHALL", "level": "should"}, "does not match original keyword"),
            ({"keyword": "NONE", "level": "must"}, "does not match original keyword"),
            ({"keyword": "OUGHT"}, "invalid Original keyword"),
            ({"categories": "bcp14, guesswork"}, "invalid Requirement categories"),
        )
        for fields, expected in cases:
            with self.subTest(fields=fields):
                self.repo.write_record(
                    7642,
                    candidate_record(7642) + card(7642, "rfc7642-1-001", **fields),
                )
                self.assert_error_contains(expected)

    def test_errata_entries_match_the_catalog(self):
        def erratum(eid: int, status: str, treatment: str) -> str:
            return source_entry(
                "source-rfc7642-002",
                kind="erratum",
                locator=f"https://www.rfc-editor.org/errata/eid{eid}",
                upstream_status=status,
                local_treatment=treatment,
                assessment="unassessed",
            )

        self.repo.write_catalog(7642, errata={"7696": "verified"})
        cases = (
            ("", "missing source-manifest entry for EID 7696"),
            (
                erratum(4979, "rejected", "rejected-non-change"),
                "EID 4979 is not cataloged for RFC 7642",
            ),
            (
                erratum(7696, "reported", "reported-hypothesis"),
                "EID 7696 has status verified, found reported",
            ),
            (
                erratum(7696, "unassessed", "pending"),
                "EID 7696 has status verified, found unassessed",
            ),
        )
        for entry, expected in cases:
            with self.subTest(expected=expected):
                self.repo.write_record(7642, add_manifest_entries(record(7642), entry))
                self.assert_error_contains(expected)

        self.repo.write_record(
            7642,
            add_manifest_entries(record(7642), erratum(7696, "verified", "base")),
        )
        self.assertEqual(self.repo.errors(), [])

    def test_manifest_rejects_parts_that_the_source_does_not_have(self):
        for kind, locator in (
            ("section", "https://www.rfc-editor.org/rfc/rfc7642.html#section-9"),
            ("appendix", "https://www.rfc-editor.org/rfc/rfc7642.html#appendix-a"),
            ("update", "https://www.rfc-editor.org/rfc/rfc9865.html#section-4"),
        ):
            with self.subTest(kind=kind):
                entry = source_entry(
                    "source-rfc7642-002",
                    kind=kind,
                    locator=locator,
                    upstream_status="unassessed",
                    local_treatment="pending",
                    assessment="unassessed",
                )
                self.repo.write_record(7642, add_manifest_entries(record(7642), entry))
                self.assert_error_contains(f"is not a cataloged {kind} of RFC 7642")

    def test_card_source_lines_must_contain_the_cited_keyword(self):
        for value, expected in (
            ("12", "Source lines must use"),
            ("L14-L12", "Source lines must use"),
            ("L9-L12", "must stay within L10-L20"),
            ("L13", "no cited Source line contains the keyword MUST"),
        ):
            with self.subTest(value=value):
                self.repo.write_record(
                    7642,
                    candidate_record(7642)
                    + card(7642, "rfc7642-1-001", source_lines=value),
                )
                self.assert_error_contains(expected)

        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(7642, "rfc7642-1-001", source_lines="L11-L12, L15"),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_unreviewed_record_cannot_claim_review_or_completion(self):
        for field, value in (
            ("Reviewer", "Alice Reviewer"),
            ("Reviewed at", "2026-07-16T12:00:00Z"),
            ("Content digest", "a" * 64),
        ):
            with self.subTest(field=field):
                text = record(7642).replace(
                    f"- {field}: `unavailable`", f"- {field}: `{value}`"
                )
                self.repo.write_record(7642, text)
                self.assert_error_contains(f"{field} must be 'unavailable'")
        for fields in ({"independent_review": "complete"}, {"overall": "complete"}):
            with self.subTest(fields=fields):
                self.repo.write_record(7642, record(7642, **fields))
                self.assert_error_contains("complete requires Normative inventory: complete")

    def test_missing_source_catalog_fails(self):
        CHECKER.catalog_path(self.repo.root, 7643).unlink()
        self.assert_error_contains("cannot read the RFC 7643 source catalog")

    def test_duplicate_and_unknown_card_fields_are_rejected(self):
        text = candidate_record(7642) + card(7642, "rfc7642-1-001")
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
            7642,
            candidate_record(7642) + card(7642, "rfc7642-1-001", source=evil),
        )
        self.assert_error_contains("Source must be an exact section/appendix URL")

    def test_manifest_locator_requires_exact_official_source(self):
        self.repo.write_record(
            7642,
            record(
                7642,
                manifest_locator="https://example.invalid/rfc7642.html",
            ),
        )
        self.assert_error_contains("Locator must be an exact official RFC 7642 locator")

    def test_official_locator_rejects_encoded_structural_delimiters_before_split(self):
        self.repo.write_record(
            7642,
            record(
                7642,
                manifest_kind="section",
                manifest_locator=(
                    "https://www.rfc-editor.org/rfc/rfc7642.html%23section-1"
                ),
            ),
        )
        self.assert_error_contains(
            "Locator must not use percent-encoded structural URL delimiters"
        )

    def test_field_continuations_are_part_of_the_value(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        text = candidate_record(7642) + card(7642, "rfc7642-1-001").replace(
            "- Notes: remaining behavior is named",
            "- Notes: alpha\n  beta\n\n  gamma",
        )
        cards, errors = CHECKER.requirement_cards(path, text)
        self.assertEqual(errors, [])
        self.assertEqual(cards[0].fields["Notes"], "alpha\nbeta\n\ngamma")

    def test_blank_line_between_fields_does_not_join_the_next_field(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        text = (
            candidate_record(7642)
            + card(7642, "rfc7642-1-001").replace(
                "- Summary: validate one independently testable behavior\n"
                "- Cross-RFC relationships:",
                "- Summary: validate one independently testable behavior\n\n"
                "- Cross-RFC relationships:",
            )
        )
        cards, errors = CHECKER.requirement_cards(path, text)
        self.assertEqual(errors, [])
        self.assertEqual(
            cards[0].fields["Summary"],
            "validate one independently testable behavior",
        )
        self.assertTrue(
            cards[0].fields["Cross-RFC relationships"].startswith(
                "none [no-cross-rfc]:"
            )
        )

    def test_dashboard_must_match_canonical_metadata(self):
        dashboard = self.repo.rfc_dir / "coverage.md"
        text = dashboard.read_text(encoding="utf-8").replace(
            "`partial` | `not-assessed`", "`complete` | `complete`", 1
        )
        dashboard.write_text(text, encoding="utf-8")
        self.assert_error_contains("RFC 7642 Overall coverage is 'complete', expected 'partial'")
        self.assert_error_contains("RFC 7642 Normative inventory is 'complete', expected 'not-assessed'")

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

    def test_aggregate_error_order_is_stable(self):
        self.repo.write_record(
            7642,
            record(7642, inventory="incomplete", include_manifest=False).replace(
                "- Reviewer: `unavailable`\n", ""
            ),
        )
        first = self.repo.errors()
        second = self.repo.errors()
        self.assertEqual(first, second)
        self.assertLess(
            next(i for i, error in enumerate(first) if "missing metadata field 'Reviewer'" in error),
            next(i for i, error in enumerate(first) if "source manifest must contain" in error),
        )


if __name__ == "__main__":
    unittest.main()
