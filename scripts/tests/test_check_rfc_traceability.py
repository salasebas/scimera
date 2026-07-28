from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import re
import shutil
import subprocess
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
    digest_algorithm: str = "unavailable",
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
- Digest algorithm: `{digest_algorithm}`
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


def errata_entries(
    rfc: int,
    *,
    assessment: str = "reviewed",
    disposition: str = "metadata",
    start: int = 2,
    provenance: dict[int, tuple[str, str]] | None = None,
) -> str:
    entries = []
    for index, eid in enumerate(sorted(CHECKER.RFC_ERRATA[rfc]), start=start):
        upstream_status, local_treatment = (provenance or {}).get(
            eid, ("unassessed", "pending")
        )
        entries.append(
            f"""
### source-rfc{rfc}-{index:03d}

- Kind: `erratum`
- Locator: https://www.rfc-editor.org/errata/eid{eid}
- Assessment: `{assessment}`
- Disposition: `{disposition}`
- Upstream status: `{upstream_status}`
- Local treatment: `{local_treatment}`
- Notes: reviewed against the RFC Editor errata record
"""
        )
    return "".join(entries)


def reviewed_errata_entries(rfc: int) -> str:
    if rfc != 7642:
        raise ValueError(f"no reviewed errata provenance fixture for RFC {rfc}")
    return errata_entries(rfc, provenance=RFC7642_ERRATA_STATUS)


def card(
    rfc: int,
    identifier: str,
    *,
    coverage: str = "partial",
    source: str | None = None,
    keyword: str = "MUST",
    level: str = "must",
    implementation: str = "[code](../../src/lib.rs#L1)",
    tests: str = "[tests](../../tests/trace.rs#L1)",
    public_api: str = "[API](../../src/lib.rs#L1)",
    fixtures: str = "none [no-wire-format]: no wire representation is involved",
    evidence_status: str = "active",
    relationships: str = "none [no-cross-rfc]: no cross-RFC relationship applies",
    notes: str = "remaining behavior is named",
    actor: str = "SCIM implementation",
    applies_when: str = "always",
    categories: str = "bcp14",
    owner: str = "crate",
    enforcement: str = "validation",
    summary: str = "validate one independently testable behavior",
) -> str:
    source = source or f"https://www.rfc-editor.org/rfc/rfc{rfc}.html#section-1"
    return f"""
### {identifier}

- Source: {source}
- Original keyword: `{keyword}`
- Canonical level: `{level}`
- Actor: {actor}
- Applies when: {applies_when}
- Requirement categories: `{categories}`
- Owner: `{owner}`
- Enforcement: `{enforcement}`
- Coverage: `{coverage}`
- Summary: {summary}
- Cross-RFC relationships: {relationships}
- Evidence status: `{evidence_status}`
- Public API: {public_api}
- Implementation: {implementation}
- Tests: {tests}
- Fixtures: {fixtures}
- Notes: {notes}
"""


def with_digest(path: Path, rfc: int, text: str) -> str:
    digest = CHECKER.content_digest_for_text(path, text, rfc)
    return text.replace(
        "- Content digest: `"
        + "0" * 64
        + "`",
        f"- Content digest: `{digest}`",
    )


RFC7642_ERRATA_STATUS = {
    7696: ("verified", "base"),
    8326: ("held-for-document-update", "document-update-compatibility"),
    8470: ("held-for-document-update", "document-update-compatibility"),
}
RFC7643_ERRATA_STATUS = {
    **{
        eid: ("verified", "base")
        for eid in {
            5368, 5606, 5607, 5990, 5991, 6004, 6727, 7522,
            8361, 8415, 8417, 8435, 8450, 8471, 8472, 8475,
        }
    },
    **{
        eid: ("held-for-document-update", "document-update-compatibility")
        for eid in {
            6001, 6005, 6403, 8279, 8280, 8281,
            8358, 8359, 8363, 8366, 8418, 8419,
        }
    },
    **{
        eid: ("reported", "reported-hypothesis")
        for eid in {5999, 6000, 6007, 6011, 8011, 8924, 9018}
    },
    **{
        eid: ("rejected", "rejected-non-change")
        for eid in {4979, 6438, 7921, 8360, 8362}
    },
}
RFC7643_NORMATIVE_REFERENCE_LOCATORS = tuple(
    f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    for rfc in (
        2119, 2141, 3553, 3629, 3966, 3986, 4647, 4648, 5234,
        5280, 5321, 5646, 6557, 7159, 7231, 7232, 7644,
    )
) + ("https://www.w3.org/TR/xmlschema11-2/#dateTime",)
RFC7643_UPDATE_LOCATORS = (
    "https://www.rfc-editor.org/rfc/rfc9865.html#section-4",
    "https://www.rfc-editor.org/rfc/rfc9967.html#section-4",
    "https://www.rfc-editor.org/rfc/rfc9865.html#section-6",
    "https://www.rfc-editor.org/rfc/rfc9967.html#section-7",
)
RFC7643_SOURCE_CONTRACTS = (
    (
        "source-rfc7643-001",
        "document",
        "https://www.rfc-editor.org/rfc/rfc7643.html",
        "base-rfc",
        "base",
    ),
    *(
        (
            f"source-rfc7643-{index:03d}",
            "section",
            f"https://www.rfc-editor.org/rfc/rfc7643.html#section-{section}",
            "base-rfc",
            "base",
        )
        for index, section in enumerate(range(1, 12), start=2)
    ),
    *(
        (
            f"source-rfc7643-{index:03d}",
            "normative-reference",
            locator,
            "incorporated-normative",
            "boundary",
        )
        for index, locator in enumerate(
            RFC7643_NORMATIVE_REFERENCE_LOCATORS, start=13
        )
    ),
    *(
        (
            f"source-rfc7643-{index:03d}",
            "erratum",
            f"https://www.rfc-editor.org/errata/eid{eid}",
            upstream_status,
            local_treatment,
        )
        for index, (eid, (upstream_status, local_treatment)) in enumerate(
            sorted(RFC7643_ERRATA_STATUS.items()), start=31
        )
    ),
    *(
        (
            f"source-rfc7643-{index:03d}",
            "update",
            locator,
            "standards-track-update",
            "boundary",
        )
        for index, locator in enumerate(RFC7643_UPDATE_LOCATORS, start=71)
    ),
)
RFC7643_DENOMINATOR_SECTION_COUNTS = (
    ("1.1", 3),
    ("1.2", 2),
    ("2", 2),
    ("2.1", 2),
    ("2.2", 4),
    ("2.3.1", 1),
    ("2.3.2", 1),
    ("2.3.3", 1),
    ("2.3.4", 1),
    ("2.3.5", 2),
    ("2.3.6", 2),
    ("2.3.7", 3),
    ("2.3.8", 2),
    ("2.4", 5),
    ("2.5", 2),
    ("3", 6),
    ("3.1", 9),
    ("3.2", 1),
    ("3.3", 3),
    ("4.1.1", 13),
    ("4.1.2", 8),
    ("4.2", 4),
    ("4.3", 4),
    ("5", 4),
    ("6", 4),
    ("7", 15),
    ("8", 4),
    ("9.1", 2),
    ("9.2", 3),
    ("9.3", 2),
    ("10.2.1", 2),
    ("10.3.1", 2),
    ("10.4", 1),
    ("11.1", 2),
)
RFC7643_CANDIDATE_REQUIREMENT_IDS = frozenset(
    f"rfc7643-{section}-{index:03d}"
    for section, count in RFC7643_DENOMINATOR_SECTION_COUNTS
    for index in range(1, count + 1)
)
REQUIREMENT_CATEGORY_ORACLE = frozenset(
    {
        "bcp14",
        "unkeyed-prose",
        "abnf",
        "datatype-definition",
        "schema-metadata",
        "cardinality",
        "cross-field-invariant",
        "discovery-shape",
        "project-evidence",
    }
)
RFC2119_DEPENDENCIES = "; ".join(
    f"depends-on | RFC 2119 | "
    f"https://www.rfc-editor.org/rfc/rfc2119.html#section-{section}"
    for section in range(1, 6)
)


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


def rfc7643_s00_cards() -> str:
    common = {
        "implementation": (
            "[checker implementation]"
            "(../../scripts/check_rfc_traceability.py#L1)"
        ),
        "tests": (
            "[checker mutation tests]"
            "(../../scripts/tests/test_check_rfc_traceability.py#L1)"
        ),
        "public_api": "[traceability policy](README.md#L1)",
        "notes": (
            "structural enforcement is active, while semantic inventory review "
            "and later implementation evidence remain open"
        ),
    }
    return "".join(
        (
            card(
                7643,
                "rfc7643-1.1-001",
                source=(
                    "https://www.rfc-editor.org/rfc/"
                    "rfc7643.html#section-1.1"
                ),
                keyword="NONE",
                level="unkeyed-normative",
                actor="library maintainers and integrators",
                categories="unkeyed-prose",
                relationships=RFC2119_DEPENDENCIES,
                **common,
            ),
            card(
                7643,
                "rfc7643-1.1-002",
                source=(
                    "https://www.rfc-editor.org/rfc/"
                    "rfc7643.html#section-1.1"
                ),
                keyword="NONE",
                level="unkeyed-normative",
                actor="source inventory reviewers",
                categories=(
                    "unkeyed-prose, abnf, datatype-definition, schema-metadata, "
                    "cardinality, cross-field-invariant, discovery-shape"
                ),
                **common,
            ),
            card(
                7643,
                "rfc7643-1.1-003",
                source=(
                    "https://www.rfc-editor.org/rfc/"
                    "rfc7643.html#section-1.1"
                ),
                keyword="NONE",
                level="unkeyed-normative",
                actor="project documentation and release reviewers",
                categories="project-evidence",
                **common,
            ),
            card(
                7643,
                "rfc7643-8-004",
                source="https://www.rfc-editor.org/rfc/rfc7643.html#section-8",
                keyword="NONE",
                level="unkeyed-normative",
                actor="fixture and traceability reviewers",
                categories="project-evidence",
                **common,
            ),
        )
    )


def rfc7643_s00_record() -> str:
    manifest = ""
    for (
        identifier,
        kind,
        locator,
        upstream_status,
        local_treatment,
    ) in RFC7643_SOURCE_CONTRACTS:
        manifest += source_entry(
            identifier,
            kind=kind,
            locator=locator,
            upstream_status=upstream_status,
            local_treatment=local_treatment,
        )
    text = record(
        7643,
        inventory="candidate",
        errata="in-progress",
        include_manifest=False,
    )
    return text.replace(
        "\n## Normative requirement inventory",
        "\n## Source manifest\n" + manifest + "\n## Normative requirement inventory",
        1,
    ) + rfc7643_s00_cards()


def promoted_rfc7643_record(path: Path) -> str:
    text = rfc7643_s00_record()
    replacements = {
        "- Source manifest: `non-exhaustive`":
            "- Source manifest: `exhaustive`",
        "- Normative inventory: `candidate`":
            "- Normative inventory: `complete`",
        "- Errata review: `in-progress`":
            "- Errata review: `complete`",
        "- Implementation audit: `initial`":
            "- Implementation audit: `complete`",
        "- Independent review: `not-started`":
            "- Independent review: `complete`",
        "- Reviewer: `unavailable`":
            "- Reviewer: `Alice Reviewer`",
        "- Reviewed at: `unavailable`":
            "- Reviewed at: `2026-07-16T12:00:00Z`",
        "- Digest algorithm: `unavailable`":
            "- Digest algorithm: `sha256`",
        "- Content digest: `unavailable`":
            f"- Content digest: `{'0' * 64}`",
        "- Audited implementation commit: `unavailable`":
            f"- Audited implementation commit: `{'a' * 40}`",
        "- Requirement count: `unavailable`":
            "- Requirement count: `4`",
        "- Coverage percentage: `unavailable`":
            "- Coverage percentage: `0.0%`",
        "- Assessment: `candidate`":
            "- Assessment: `reviewed`",
        "- Disposition: `pending`":
            "- Disposition: `metadata`",
    }
    for old, new in replacements.items():
        text = text.replace(old, new)
    section_eight = source_entry(
        "source-rfc7643-009",
        kind="section",
        locator="https://www.rfc-editor.org/rfc/rfc7643.html#section-8",
        upstream_status="base-rfc",
        local_treatment="base",
        assessment="reviewed",
        disposition="metadata",
    )
    text = text.replace(
        section_eight,
        section_eight.replace(
            "- Disposition: `metadata`",
            "- Disposition: `inventory`",
        ),
        1,
    )
    subsection = source_entry(
        "source-rfc7643-073",
        kind="section",
        locator="https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1",
        upstream_status="base-rfc",
        local_treatment="base",
        assessment="reviewed",
        disposition="inventory",
    )
    text = text.replace(
        "\n## Normative requirement inventory",
        subsection + "\n## Normative requirement inventory",
        1,
    )
    return with_digest(path, 7643, text)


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
        contract_dir = self.rfc_dir / "contracts"
        contract_dir.mkdir()
        source_contract_dir = SCRIPT.parents[1] / "docs" / "rfcs" / "contracts"
        for rfc in CHECKER.INVENTORY_CONTRACT_RFCS:
            shutil.copyfile(
                source_contract_dir / f"rfc{rfc}.json",
                contract_dir / f"rfc{rfc}.json",
            )
        (self.rfc_dir / "README.md").write_text("# Method\n", encoding="utf-8")
        (self.rfc_dir / "TEMPLATE.md").write_text("# Template\n", encoding="utf-8")
        for rfc in CHECKER.RFC_IDS:
            self.write_record(
                rfc,
                rfc7643_s00_record() if rfc == 7643 else record(rfc),
            )
        (self.root / "src").mkdir()
        (self.root / "src" / "lib.rs").write_text("// code\n", encoding="utf-8")
        (self.root / "tests").mkdir()
        (self.root / "tests" / "trace.rs").write_text("// test\n", encoding="utf-8")
        (self.root / "fixtures").mkdir()
        (self.root / "fixtures" / "example.json").write_text("{}\n", encoding="utf-8")
        (self.root / "scripts" / "tests").mkdir(parents=True)
        (self.root / "scripts" / "check_rfc_traceability.py").write_text(
            "# checker\n", encoding="utf-8"
        )
        (self.root / "scripts" / "tests" / "test_check_rfc_traceability.py").write_text(
            "# tests\n", encoding="utf-8"
        )
        self.sync_dashboard()
        self.git("init", "--quiet")
        self.git("config", "user.name", "Traceability Test")
        self.git("config", "user.email", "traceability@example.invalid")
        self.initial_commit = self.commit_all("initial fixture")

    def git(self, *args: str) -> str:
        result = subprocess.run(
            ["git", "-C", str(self.root), *args],
            check=True,
            capture_output=True,
            text=True,
        )
        return result.stdout.strip()

    def commit_all(self, message: str) -> str:
        self.git("add", "--all")
        self.git("commit", "--quiet", "-m", message)
        return self.git("rev-parse", "HEAD")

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

    def contract_path(self, rfc: int) -> Path:
        return self.repo.rfc_dir / "contracts" / f"rfc{rfc}.json"

    def contract_data(self, rfc: int) -> dict[str, object]:
        return json.loads(self.contract_path(rfc).read_text(encoding="utf-8"))

    def write_contract(self, rfc: int, data: dict[str, object]) -> None:
        self.contract_path(rfc).write_text(
            json.dumps(data, indent=2) + "\n", encoding="utf-8"
        )

    def make_closure_eligible(self) -> str:
        for rfc in CHECKER.INVENTORY_CONTRACT_RFCS:
            data = self.contract_data(rfc)
            candidates = data["candidate_requirements"]
            first = candidates[0]
            data["stage"] = "reviewed"
            data["completion_denominator"] = {
                "schema": CHECKER.COMPLETION_DENOMINATOR_SCHEMA,
                "candidate_payload_digest": (
                    CHECKER.EXPECTED_CANDIDATE_PAYLOAD_DIGESTS[rfc]
                ),
                "rows": [
                    {
                        "id": first[0],
                        "candidate_ids": [first[0]],
                        "fields": {
                            "Source": first[1],
                            "Original keyword": first[2],
                            "Canonical level": "unkeyed-normative",
                            "Actor": first[3],
                            "Applies when": "test-only reviewed condition",
                            "Requirement categories": "project-evidence",
                            "Owner": "shared",
                            "Enforcement": first[4],
                            "Summary": first[5],
                            "Cross-RFC relationships": (
                                "none [no-cross-rfc]: test-only reviewed denominator"
                            ),
                        },
                        "review_rationale": "test-only reviewed row",
                    }
                ],
                "excluded_candidate_rows": [
                    {
                        "candidate_id": row[0],
                        "review_rationale": "test-only reviewed exclusion",
                    }
                    for row in candidates[1:]
                ],
            }
            self.write_contract(rfc, data)
            record_path = self.repo.rfc_dir / f"rfc{rfc}.md"
            record_text = record_path.read_text(encoding="utf-8")
            record_text = re.sub(
                r"^- Normative inventory: `(?:not-assessed|candidate)`$",
                "- Normative inventory: `reviewed`",
                record_text,
                count=1,
                flags=re.MULTILINE,
            )
            record_path.write_text(record_text, encoding="utf-8")
        self.repo.sync_dashboard()
        return self.repo.commit_all("test-only reviewed closure eligibility")

    def reviewed_manifest_for_contract(
        self, rfc: int
    ) -> list[CHECKER.SourceManifestEntry]:
        data = self.contract_data(rfc)
        source_file = self.repo.rfc_dir / f"rfc{rfc}.md"
        entries: list[CHECKER.SourceManifestEntry] = []
        grouped_ids = [
            row[0]
            for row in data["source_parts"]
            if row[1] in {"front-matter", "back-matter"}
        ]

        def add(
            kind: str,
            locator: str,
            upstream_status: str,
            local_treatment: str,
            notes: str,
        ) -> None:
            entries.append(
                CHECKER.SourceManifestEntry(
                    identifier=f"source-rfc{rfc}-{len(entries) + 1:03d}",
                    rfc=rfc,
                    fields={
                        "Kind": kind,
                        "Locator": locator,
                        "Assessment": "reviewed",
                        "Disposition": "metadata",
                        "Upstream status": upstream_status,
                        "Local treatment": local_treatment,
                        "Notes": notes,
                    },
                    source_file=source_file,
                )
            )

        add(
            "document",
            f"https://www.rfc-editor.org/rfc/rfc{rfc}.html",
            "base-rfc",
            "base",
            "; ".join(grouped_ids),
        )
        for identifier, kind, locator, *_ in data["source_parts"]:
            if kind == "section":
                add("section", locator, "base-rfc", "base", identifier)
        for locator in data["normative_references"]:
            add(
                "normative-reference",
                locator,
                "incorporated-normative",
                "boundary",
                "reviewed incorporated boundary",
            )
        for locator, _digest in data["updates"]:
            add(
                "update",
                locator,
                "standards-track-update",
                "boundary",
                "reviewed standards-track update",
            )
        for eid, upstream_status, local_treatment in data["errata"]:
            add(
                "erratum",
                f"https://www.rfc-editor.org/errata/eid{eid}",
                upstream_status,
                local_treatment,
                "reviewed RFC Editor erratum",
            )
        return entries

    def test_rfc7643_and_rfc7644_contracts_freeze_exhaustive_baselines(self):
        contracts, errors = CHECKER.load_inventory_contracts(self.repo.root)
        self.assertEqual(errors, [])
        expected = {
            7643: (57, 18, 4, 122),
            7644: (64, 17, 2, 294),
        }
        for rfc, counts in expected.items():
            with self.subTest(rfc=rfc):
                contract = contracts[rfc]
                self.assertEqual(
                    (
                        len(contract.data["source_parts"]),
                        len(contract.data["normative_references"]),
                        len(contract.data["updates"]),
                        len(contract.data["candidate_requirements"]),
                    ),
                    counts,
                )
                self.assertEqual(
                    {row[0] for row in contract.data["errata"]},
                    CHECKER.RFC_ERRATA[rfc],
                )
                self.assertIsNone(contract.data["completion_denominator"])

    def test_rfc7643_update_boundary_keeps_runtime_and_iana_effects_distinct(self):
        contracts, errors = CHECKER.load_inventory_contracts(SCRIPT.parents[1])
        self.assertEqual(errors, [])
        contract = contracts[7643]
        self.assertEqual(
            tuple(row[0] for row in contract.data["updates"]),
            RFC7643_UPDATE_LOCATORS,
        )
        update_sources = {
            row[2]: (row[3], row[4])
            for row in contract.data["record_sources"]
            if row[1] == "update"
        }
        self.assertEqual(
            update_sources,
            {
                locator: ("standards-track-update", "boundary")
                for locator in RFC7643_UPDATE_LOCATORS
            },
        )
        record_text = (SCRIPT.parents[1] / "docs/rfcs/rfc7643.md").read_text(
            encoding="utf-8"
        )
        for locator in RFC7643_UPDATE_LOCATORS:
            self.assertIn(f"- Locator: {locator}", record_text)
        self.assertIn(
            "section 4 updates optional pagination discovery metadata",
            record_text,
        )
        self.assertIn(
            "section 4 updates optional security-events discovery metadata",
            record_text,
        )
        self.assertIn(
            "section 6 is retained as an IANA traceability effect",
            record_text,
        )
        self.assertIn(
            "section 7 is retained as an IANA traceability effect",
            record_text,
        )

    def test_inventory_contract_rejects_missing_source_part(self):
        data = self.contract_data(7644)
        missing_locator = (
            "https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12"
        )
        data["source_parts"] = [
            row for row in data["source_parts"] if row[2] != missing_locator
        ]
        self.write_contract(7644, data)
        self.assert_error_contains(
            "source_parts must contain the frozen candidate 64 parts"
        )
        self.assert_error_contains(
            f"source {missing_locator!r} is absent from source_parts"
        )

    def test_inventory_contract_rejects_stale_baseline_provenance(self):
        data = self.contract_data(7643)
        data["baseline"]["official_text_sha256"] = "0" * 64
        self.write_contract(7643, data)
        self.assert_error_contains("baseline provenance is stale")

    def test_inventory_contract_rejects_malformed_stage_without_crashing(self):
        base = self.contract_data(7643)
        for malformed in ([], {}, 1, True, None):
            with self.subTest(stage=malformed):
                data = json.loads(json.dumps(base))
                data["stage"] = malformed
                errors = CHECKER.validate_inventory_contract(
                    self.contract_path(7643), 7643, data
                )
                self.assertTrue(
                    any("stage must be a JSON string" in error for error in errors),
                    errors,
                )

    def test_json_loading_rejects_duplicate_keys_at_nested_depths(self):
        contract_path = self.contract_path(7643)
        contract_text = contract_path.read_text(encoding="utf-8").replace(
            '"baseline": {',
            '"baseline": {"issue": "shadowed",',
            1,
        )
        contract_path.write_text(contract_text, encoding="utf-8")
        _, errors = CHECKER.load_inventory_contracts(self.repo.root)
        self.assertTrue(
            any("duplicate JSON key 'issue'" in error for error in errors),
            errors,
        )

        contract_path.write_text(
            (SCRIPT.parents[1] / "docs/rfcs/contracts/rfc7643.json").read_text(
                encoding="utf-8"
            ),
            encoding="utf-8",
        )
        receipt_path = self.repo.root / "duplicate-receipt.json"
        receipt_path.write_text(
            """{
  "schema": "scimera-rfc-closure-receipt-v3",
  "request": {},
  "reviews": [{
    "kind": "affected-rfc",
    "verdict": "rejected",
    "verdict": "accepted"
  }]
}
""",
            encoding="utf-8",
        )
        result = subprocess.run(
            [
                sys.executable,
                str(SCRIPT),
                "--root",
                str(self.repo.root),
                "--verify-closure-receipt",
                str(receipt_path),
                "--implementation-commit",
                self.repo.initial_commit,
            ],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("duplicate JSON key 'verdict'", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_inventory_contract_rejects_count_preserving_substitutions(self):
        base = self.contract_data(7644)
        mutations = {
            "source part": lambda data: data["source_parts"].__setitem__(
                1,
                [
                    "part-rfc7644-section-99",
                    "section",
                    "https://www.rfc-editor.org/rfc/rfc7644.html#section-99",
                ],
            ),
            "normative reference": lambda data: data[
                "normative_references"
            ].__setitem__(
                0, "https://www.rfc-editor.org/rfc/rfc9999.html"
            ),
            "update": lambda data: data["updates"].__setitem__(
                0,
                [
                    "https://www.rfc-editor.org/rfc/rfc9999.html#section-1",
                    "0" * 64,
                ],
            ),
            "requirement ID": lambda data: data[
                "candidate_requirements"
            ][0].__setitem__(0, "rfc7644-1.2-999"),
            "requirement semantics": lambda data: data[
                "candidate_requirements"
            ][0].__setitem__(5, "substituted outcome"),
        }
        for label, mutate in mutations.items():
            with self.subTest(label=label):
                data = json.loads(json.dumps(base))
                mutate(data)
                self.write_contract(7644, data)
                self.assert_error_contains(
                    "candidate payload digest does not match the pinned "
                    "prerequisite extraction"
                )

    def test_inventory_contract_reconciles_complete_errata_catalog(self):
        data = self.contract_data(7644)
        missing_eid = data["errata"][0][0]
        data["errata"] = data["errata"][1:]
        self.write_contract(7644, data)
        self.assert_error_contains(
            f"errata contract is missing cataloged RFC 7644 EIDs: {missing_eid}"
        )

    def test_human_completion_denominator_can_split_reclassify_and_exclude_candidates(self):
        data = self.contract_data(7644)
        candidates = data["candidate_requirements"]
        first_id, first_source = candidates[0][:2]
        fields = {
            "Source": first_source,
            "Original keyword": "MUST",
            "Canonical level": "must",
            "Actor": "test-only actor",
            "Applies when": "test-only condition",
            "Requirement categories": "bcp14",
            "Owner": "adapter",
            "Enforcement": "adapter-contract",
            "Summary": "test-only reviewed outcome",
            "Cross-RFC relationships": (
                "none [no-cross-rfc]: test-only denominator fixture"
            ),
        }
        data["stage"] = "reviewed"
        data["completion_denominator"] = {
            "schema": CHECKER.COMPLETION_DENOMINATOR_SCHEMA,
            "candidate_payload_digest": (
                CHECKER.EXPECTED_CANDIDATE_PAYLOAD_DIGESTS[7644]
            ),
            "rows": [
                {
                    "id": "rfc7644-1.2-901",
                    "candidate_ids": [first_id],
                    "fields": fields,
                    "review_rationale": "test-only split half one",
                },
                {
                    "id": "rfc7644-1.2-902",
                    "candidate_ids": [first_id],
                    "fields": {**fields, "Summary": "test-only split half two"},
                    "review_rationale": "test-only split half two",
                },
            ],
            "excluded_candidate_rows": [
                {
                    "candidate_id": row[0],
                    "review_rationale": "test-only exclusion fixture",
                }
                for row in candidates[1:]
            ],
        }
        errors = CHECKER.validate_inventory_contract(
            self.contract_path(7644), 7644, data
        )
        self.assertEqual(errors, [])
        contract = CHECKER.InventoryContract(
            path=self.contract_path(7644), rfc=7644, data=data
        )
        self.assertEqual(
            contract.completion_requirement_ids,
            {"rfc7644-1.2-901", "rfc7644-1.2-902"},
        )
        self.assertNotEqual(
            contract.completion_requirement_ids,
            contract.candidate_requirement_ids,
        )

    def test_reviewed_cards_bind_every_completion_semantic_field(self):
        path = self.repo.rfc_dir / "rfc7644.md"
        identifier = "rfc7644-1-001"
        source = "https://www.rfc-editor.org/rfc/rfc7644.html#section-1"
        fields = {
            "Source": source,
            "Original keyword": "MUST",
            "Canonical level": "must",
            "Actor": "SCIM implementation",
            "Applies when": "always",
            "Requirement categories": "bcp14",
            "Owner": "crate",
            "Enforcement": "validation",
            "Summary": "validate one independently testable behavior",
            "Cross-RFC relationships": (
                "none [no-cross-rfc]: no cross-RFC relationship applies"
            ),
        }
        contract = CHECKER.InventoryContract(
            path=self.contract_path(7644),
            rfc=7644,
            data={
                "stage": "reviewed",
                "completion_denominator": {
                    "rows": [
                        {
                            "id": identifier,
                            "candidate_ids": [],
                            "fields": fields,
                            "review_rationale": "test-only semantic fixture",
                        }
                    ]
                },
            },
        )
        base = "## Normative requirement inventory\n" + card(
            7644, identifier, source=source
        )
        cards, parse_errors = CHECKER.requirement_cards(path, base)
        self.assertEqual(parse_errors, [])
        self.assertEqual(
            CHECKER.validate_completion_card_semantics(path, cards, contract),
            [],
        )
        for field in CHECKER.COMPLETION_SEMANTIC_FIELDS:
            with self.subTest(field=field):
                marker = f"- {field}:"
                mutated_lines = []
                for line in base.splitlines():
                    if line.startswith(marker):
                        mutated_lines.append(f"{marker} deliberately wrong")
                    else:
                        mutated_lines.append(line)
                mutated_cards, parse_errors = CHECKER.requirement_cards(
                    path, "\n".join(mutated_lines)
                )
                self.assertEqual(parse_errors, [])
                errors = CHECKER.validate_completion_card_semantics(
                    path, mutated_cards, contract
                )
                self.assertTrue(
                    any(f"field {field}" in error for error in errors), errors
                )

    def test_reviewed_source_domains_require_exact_live_reconciliation(self):
        contract_data = self.contract_data(7644)
        contract = CHECKER.InventoryContract(
            path=self.contract_path(7644), rfc=7644, data=contract_data
        )
        grouped_ids = [
            row[0]
            for row in contract_data["source_parts"]
            if row[1] in {"front-matter", "back-matter"}
        ]
        manifest = self.reviewed_manifest_for_contract(7644)
        self.assertEqual(
            CHECKER.validate_reviewed_source_domains(
                self.repo.rfc_dir / "rfc7644.md", manifest, contract
            ),
            [],
        )
        section_entry = next(
            entry for entry in manifest if entry.fields["Kind"] == "section"
        )
        missing_section = [entry for entry in manifest if entry is not section_entry]
        errors = CHECKER.validate_reviewed_source_domains(
            self.repo.rfc_dir / "rfc7644.md", missing_section, contract
        )
        self.assertTrue(
            any("source part is not reconciled" in error for error in errors)
        )
        manifest[0].fields["Notes"] = grouped_ids[0]
        errors = CHECKER.validate_reviewed_source_domains(
            self.repo.rfc_dir / "rfc7644.md", manifest, contract
        )
        self.assertTrue(any(grouped_ids[1] in error for error in errors), errors)

        manifest = self.reviewed_manifest_for_contract(7644)
        for kind, message in (
            ("normative-reference", "normative reference is missing"),
            ("update", "standards-track update is missing"),
            ("erratum", "erratum is missing"),
        ):
            with self.subTest(omitted_kind=kind):
                omitted = next(
                    entry for entry in manifest if entry.fields["Kind"] == kind
                )
                errors = CHECKER.validate_reviewed_source_domains(
                    self.repo.rfc_dir / "rfc7644.md",
                    [entry for entry in manifest if entry is not omitted],
                    contract,
                )
                self.assertTrue(any(message in error for error in errors), errors)

        mutations = (
            (
                "normative-reference",
                "cited-informative",
                "boundary",
                "normative reference provenance must be exactly",
            ),
            (
                "update",
                "unassessed",
                "pending",
                "standards-track update provenance must be exactly",
            ),
            (
                "erratum",
                "reported",
                "reported-hypothesis",
                "erratum provenance must be exactly",
            ),
        )
        for kind, upstream_status, local_treatment, message in mutations:
            with self.subTest(mutated_kind=kind):
                mutated_manifest = self.reviewed_manifest_for_contract(7644)
                mutated = next(
                    entry
                    for entry in mutated_manifest
                    if entry.fields["Kind"] == kind
                )
                mutated.fields["Upstream status"] = upstream_status
                mutated.fields["Local treatment"] = local_treatment
                errors = CHECKER.validate_reviewed_source_domains(
                    self.repo.rfc_dir / "rfc7644.md",
                    mutated_manifest,
                    contract,
                )
                self.assertTrue(
                    any(message in error for error in errors), errors
                )

    def test_closure_request_rejects_nonexistent_stale_and_dirty_commits(self):
        with self.assertRaisesRegex(ValueError, "does not resolve to a commit"):
            CHECKER.closure_request_for_repository(self.repo.root, "0" * 40)

        old_commit = self.repo.initial_commit
        readme = self.repo.rfc_dir / "README.md"
        readme.write_text("# changed\n", encoding="utf-8")
        new_commit = self.repo.commit_all("move head")
        self.assertNotEqual(old_commit, new_commit)
        with self.assertRaisesRegex(ValueError, "does not match repository HEAD"):
            CHECKER.closure_request_for_repository(self.repo.root, old_commit)

        text = self.contract_path(7644).read_text(encoding="utf-8")
        self.contract_path(7644).write_text(text + "\n", encoding="utf-8")
        with self.assertRaisesRegex(
            ValueError, "differs from exact implementation commit blob"
        ):
            CHECKER.closure_request_for_repository(self.repo.root, new_commit)

    def test_closure_request_compares_hidden_worktree_edits_to_commit_blobs(self):
        record_path = self.repo.rfc_dir / "rfc7643.md"
        relative_path = "docs/rfcs/rfc7643.md"
        original = record_path.read_text(encoding="utf-8")
        mutated = original.replace(
            "plan-backed candidate source entry pending independent semantic review",
            "hidden semantic substitution",
            1,
        )
        for flag, clear_flag in (
            ("--assume-unchanged", "--no-assume-unchanged"),
            ("--skip-worktree", "--no-skip-worktree"),
        ):
            with self.subTest(flag=flag):
                self.repo.git("update-index", flag, relative_path)
                record_path.write_text(mutated, encoding="utf-8")
                self.assertEqual(self.repo.git("status", "--porcelain"), "")
                with self.assertRaisesRegex(
                    ValueError, "differs from exact implementation commit blob"
                ):
                    CHECKER.closure_request_for_repository(
                        self.repo.root, self.repo.initial_commit
                    )
                self.repo.git("update-index", clear_flag, relative_path)
                record_path.write_text(original, encoding="utf-8")

    def test_closure_cli_reports_invalid_commit_state_without_tracebacks(self):
        def run(implementation_commit: str) -> subprocess.CompletedProcess[str]:
            return subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--root",
                    str(self.repo.root),
                    "--emit-closure-request",
                    "--implementation-commit",
                    implementation_commit,
                ],
                check=False,
                capture_output=True,
                text=True,
            )

        nonexistent = run("0" * 40)
        self.assertEqual(nonexistent.returncode, 2)
        self.assertIn(
            "cannot emit RFC closure request: implementation commit "
            + "0" * 40
            + " does not resolve to a commit",
            nonexistent.stderr,
        )
        self.assertNotIn("Traceback", nonexistent.stderr)

        old_commit = self.repo.initial_commit
        readme = self.repo.rfc_dir / "README.md"
        readme.write_text("# changed\n", encoding="utf-8")
        new_commit = self.repo.commit_all("move head for CLI diagnostics")
        stale = run(old_commit)
        self.assertEqual(stale.returncode, 2)
        self.assertIn("does not match repository HEAD", stale.stderr)
        self.assertNotIn("Traceback", stale.stderr)

        contract_path = self.contract_path(7644)
        contract_path.write_text(
            contract_path.read_text(encoding="utf-8") + "\n",
            encoding="utf-8",
        )
        dirty = run(new_commit)
        self.assertEqual(dirty.returncode, 2)
        self.assertIn("differs from exact implementation commit blob", dirty.stderr)
        self.assertNotIn("Traceback", dirty.stderr)

    def test_closure_request_digest_binds_commit_contracts_and_records(self):
        implementation_commit = self.repo.initial_commit
        request = CHECKER.closure_request_for_repository(
            self.repo.root, implementation_commit
        )
        self.assertEqual(
            CHECKER.validate_closure_request(
                self.repo.root, request, implementation_commit
            ),
            [],
        )
        record_path = self.repo.rfc_dir / "rfc7644.md"
        record_text = record_path.read_text(encoding="utf-8").replace(
            "placeholder document entry pending a literal source inventory",
            "changed closure-bound record semantics",
        )
        self.repo.write_record(7644, record_text)
        changed_commit = self.repo.commit_all("change covered content")
        errors = CHECKER.validate_closure_request(
            self.repo.root, request, changed_commit
        )
        self.assertTrue(
            any("canonical_digest is stale" in error for error in errors),
            errors,
        )
        self.assertTrue(
            any("inventories" in error for error in errors),
            errors,
        )
        self.assertTrue(
            any("exact reviewed commit" in error for error in errors), errors
        )

    def test_candidate_request_is_preclosure_and_cannot_verify_a_receipt(self):
        implementation_commit = self.repo.initial_commit
        request = CHECKER.closure_request_for_repository(
            self.repo.root, implementation_commit
        )
        self.assertEqual(request["request_phase"], "pre-closure")
        reviewers = {
            "affected-rfc": "github:avery-scope",
            "code-security-api": "github:casey-code",
            "standards-spec": "github:sam-standards",
            "final-normative": "github:nora-normative",
        }
        reviews = []
        for kind in sorted(CHECKER.REQUIRED_REVIEW_KINDS):
            review = {
                "kind": kind,
                "reviewer_id": reviewers[kind],
                "reviewed_at": "2026-07-27T12:00:00Z",
                "implementation_commit": implementation_commit,
                "canonical_digest": request["canonical_digest"],
                "verdict": "accepted",
            }
            if kind == "affected-rfc":
                review["affected_rfcs"] = [7643, 7644]
            reviews.append(review)
        receipt = {
            "schema": CHECKER.CLOSURE_RECEIPT_SCHEMA,
            "request": request,
            "reviews": reviews,
        }
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        for rfc in CHECKER.INVENTORY_CONTRACT_RFCS:
            self.assertTrue(
                any(
                    f"RFC {rfc} contract stage is 'candidate'" in error
                    for error in errors
                ),
                errors,
            )
        self.assertTrue(
            any("pre-closure request cannot verify a closure receipt" in error for error in errors),
            errors,
        )

    def test_closure_receipt_requires_all_human_and_independent_reviews(self):
        implementation_commit = self.make_closure_eligible()
        request = CHECKER.closure_request_for_repository(
            self.repo.root, implementation_commit
        )
        self.assertEqual(request["request_phase"], "closure")
        digest = request["canonical_digest"]
        reviewers = {
            "affected-rfc": "github:avery-scope",
            "code-security-api": "github:casey-code",
            "standards-spec": "github:sam-standards",
            "final-normative": "github:nora-normative",
        }
        reviews = []
        for kind in sorted(CHECKER.REQUIRED_REVIEW_KINDS):
            review = {
                "kind": kind,
                "reviewer_id": reviewers[kind],
                "reviewed_at": "2026-07-27T12:00:00Z",
                "implementation_commit": implementation_commit,
                "canonical_digest": digest,
                "verdict": "accepted",
            }
            if kind == "affected-rfc":
                review["affected_rfcs"] = [7643, 7644]
            reviews.append(review)
        receipt = {
            "schema": CHECKER.CLOSURE_RECEIPT_SCHEMA,
            "request": request,
            "reviews": reviews,
        }
        self.assertEqual(
            CHECKER.validate_closure_receipt(
                self.repo.root, receipt, implementation_commit
            ),
            [],
        )
        affected_review = next(
            review for review in reviews if review["kind"] == "affected-rfc"
        )
        affected_review["affected_rfcs"] = [7643, 7644, 9865]
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        self.assertTrue(
            any(
                "must exactly equal the request candidate set" in error
                for error in errors
            ),
            errors,
        )
        affected_review["affected_rfcs"] = [7643, 7644]

        malformed_values = (
            [7643, 7644, []],
            [7643, 7644, {}],
            [7643, 7644, "9865"],
            [7643, 7644, True],
        )
        for malformed in malformed_values:
            with self.subTest(affected_rfcs=malformed):
                affected_review["affected_rfcs"] = malformed
                errors = CHECKER.validate_closure_receipt(
                    self.repo.root, receipt, implementation_commit
                )
                self.assertTrue(
                    any(
                        "affected_rfcs[2] must be a positive non-Boolean integer"
                        in error
                        for error in errors
                    ),
                    errors,
                )
        affected_review["affected_rfcs"] = [7643, 7644, 7644]
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        self.assertTrue(
            any("duplicates RFC 7644" in error for error in errors)
        )
        affected_review["affected_rfcs"] = [7643, 0]
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        self.assertTrue(
            any(
                "affected_rfcs[1] must be a positive" in error
                for error in errors
            )
        )
        affected_review["affected_rfcs"] = [7643, 7644]

        standards_review = next(
            review
            for review in reviews
            if review["kind"] == "standards-spec"
        )
        standards_review["reviewer_id"] = " GITHUB:CASEY-CODE "
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        self.assertTrue(
            any("normalized reviewer IDs are not independent" in error for error in errors),
            errors,
        )
        self.assertTrue(
            any("reviewer_id must be canonical" in error for error in errors), errors
        )
        standards_review["reviewer_id"] = reviewers["standards-spec"]
        receipt["reviews"] = [
            review
            for review in reviews
            if review["kind"] != "final-normative"
        ]
        errors = CHECKER.validate_closure_receipt(
            self.repo.root, receipt, implementation_commit
        )
        self.assertTrue(
            any("final-normative" in error for error in errors), errors
        )

    def test_closure_receipt_reviews_reject_unknown_or_wrong_kind_fields(self):
        implementation_commit = self.make_closure_eligible()
        request = CHECKER.closure_request_for_repository(
            self.repo.root, implementation_commit
        )
        common = {
            "reviewer_id": "github:reviewer",
            "reviewed_at": "2026-07-27T12:00:00Z",
            "implementation_commit": implementation_commit,
            "canonical_digest": request["canonical_digest"],
            "verdict": "accepted",
        }
        cases = (
            {
                "kind": "code-security-api",
                **common,
                "unexpected": "overposted",
            },
            {
                "kind": "code-security-api",
                **common,
                "affected_rfcs": [7643, 7644],
            },
            {"kind": "affected-rfc", **common},
        )
        for review in cases:
            with self.subTest(fields=sorted(review)):
                receipt = {
                    "schema": CHECKER.CLOSURE_RECEIPT_SCHEMA,
                    "request": request,
                    "reviews": [review],
                }
                errors = CHECKER.validate_closure_receipt(
                    self.repo.root, receipt, implementation_commit
                )
                self.assertTrue(
                    any("fields must be exactly" in error for error in errors),
                    errors,
                )

    def test_valid_minimal_not_assessed_inventory(self):
        self.assertEqual(self.repo.errors(), [])

    def test_rfc7643_s00_binds_every_source_to_its_stable_id(self):
        base = rfc7643_s00_record()
        self.assertEqual(len(RFC7643_SOURCE_CONTRACTS), 74)
        for (
            identifier,
            kind,
            locator,
            upstream_status,
            local_treatment,
        ) in RFC7643_SOURCE_CONTRACTS:
            entry = source_entry(
                identifier,
                kind=kind,
                locator=locator,
                upstream_status=upstream_status,
                local_treatment=local_treatment,
            )
            expected = f"RFC 7643 expected source ID is missing: {identifier}"
            with self.subTest(identifier=identifier, mutation="deletion"):
                self.repo.write_record(7643, base.replace(entry, "", 1))
                self.assert_error_contains(expected)
            with self.subTest(identifier=identifier, mutation="rename"):
                renamed = entry.replace(
                    f"### {identifier}",
                    "### source-rfc7643-999",
                    1,
                )
                self.repo.write_record(7643, base.replace(entry, renamed, 1))
                self.assert_error_contains(expected)

    def test_rfc7643_s00_requires_expected_requirement_id_and_actor(self):
        text = rfc7643_s00_record()
        expected_card = card(
            7643,
            "rfc7643-1.1-003",
            source=(
                "https://www.rfc-editor.org/rfc/"
                "rfc7643.html#section-1.1"
            ),
            keyword="NONE",
            level="unkeyed-normative",
            actor="project documentation and release reviewers",
            categories="project-evidence",
            implementation=(
                "[checker implementation]"
                "(../../scripts/check_rfc_traceability.py#L1)"
            ),
            tests=(
                "[checker mutation tests]"
                "(../../scripts/tests/test_check_rfc_traceability.py#L1)"
            ),
            public_api="[traceability policy](README.md#L1)",
            notes=(
                "structural enforcement is active, while semantic inventory "
                "review and later implementation evidence remain open"
            ),
        )
        self.repo.write_record(7643, text.replace(expected_card, "", 1))
        self.assert_error_contains(
            "RFC 7643 expected present requirement ID is missing: "
            "rfc7643-1.1-003"
        )

        self.repo.write_record(
            7643,
            text.replace(
                "- Actor: source inventory reviewers\n",
                "",
                1,
            ),
        )
        self.assert_error_contains(
            "rfc7643-1.1-002: missing required field 'Actor'"
        )

    def test_rfc7643_s00_binds_unkeyed_denominator_categories_to_its_card(self):
        text = rfc7643_s00_record().replace(
            "unkeyed-prose, abnf, datatype-definition",
            "unkeyed-prose, datatype-definition",
            1,
        )
        self.repo.write_record(7643, text)
        self.assert_error_contains("requirement contract rfc7643-1.1-002 field Requirement categories must be exactly")

    def test_rfc7643_s00_binds_each_present_card_semantic_field(self):
        field_mutations = (
            (
                "Source",
                "https://www.rfc-editor.org/rfc/rfc7643.html#section-11",
            ),
            ("Original keyword", "`MUST`"),
            ("Canonical level", "`must`"),
            ("Requirement categories", "`bcp14`"),
        )
        for identifier in (
            "rfc7643-1.1-001",
            "rfc7643-1.1-002",
            "rfc7643-1.1-003",
            "rfc7643-8-004",
        ):
            for field, replacement in field_mutations:
                with self.subTest(identifier=identifier, field=field):
                    text = rfc7643_s00_record()
                    block = next(
                        item
                        for item in re.findall(
                            r"\n### rfc7643-[^\n]+\n.*?(?=\n### |\Z)",
                            text,
                            flags=re.DOTALL,
                        )
                        if item.startswith(f"\n### {identifier}\n")
                    )
                    mutated = re.sub(
                        rf"^- {re.escape(field)}:.*$",
                        f"- {field}: {replacement}",
                        block,
                        count=1,
                        flags=re.MULTILINE,
                    )
                    self.repo.write_record(
                        7643, text.replace(block, mutated, 1)
                    )
                    self.assert_error_contains(
                        f"requirement contract {identifier} field {field}"
                    )

    def test_rfc7643_s00_binds_keyword_category_and_rfc2119_dependencies(self):
        text = rfc7643_s00_record()
        exercised_contract_fields = set()
        mutations = (
            (
                "- Original keyword: `NONE`",
                "- Original keyword: `MUST`",
                "Original keyword",
            ),
            (
                "- Requirement categories: `unkeyed-prose`",
                "- Requirement categories: `bcp14`",
                "Requirement categories",
            ),
            (
                RFC2119_DEPENDENCIES,
                RFC2119_DEPENDENCIES.replace(
                    "#section-5",
                    "#section-4",
                    1,
                ),
                "Cross-RFC relationships",
            ),
            (
                RFC2119_DEPENDENCIES,
                "none [no-cross-rfc]: removed dependency regression",
                "Cross-RFC relationships",
            ),
        )
        for original, replacement, field in mutations:
            with self.subTest(original=original):
                self.repo.write_record(
                    7643, text.replace(original, replacement, 1)
                )
                self.assert_error_contains(
                    f"requirement contract rfc7643-1.1-001 field {field}"
                )
                exercised_contract_fields.add(field)
        expected_contract_fields = {
            "Original keyword",
            "Requirement categories",
            "Cross-RFC relationships",
        }
        self.assertEqual(exercised_contract_fields, expected_contract_fields)

    def test_rfc7643_s00_requires_source_provenance_fields(self):
        text = rfc7643_s00_record().replace(
            "- Upstream status: `base-rfc`\n",
            "",
            1,
        )
        self.repo.write_record(7643, text)
        self.assert_error_contains(
            "source-rfc7643-001: missing required field 'Upstream status'"
        )

        text = rfc7643_s00_record().replace(
            "- Local treatment: `base`\n",
            "",
            1,
        )
        self.repo.write_record(7643, text)
        self.assert_error_contains(
            "source-rfc7643-001: missing required field 'Local treatment'"
        )

    def test_rfc7643_s00_reconciles_every_erratum_status_and_treatment(self):
        base = rfc7643_s00_record()
        errata_contracts = (
            contract for contract in RFC7643_SOURCE_CONTRACTS
            if contract[1] == "erratum"
        )
        for (
            identifier,
            kind,
            locator,
            upstream_status,
            local_treatment,
        ) in errata_contracts:
            entry = source_entry(
                identifier,
                kind=kind,
                locator=locator,
                upstream_status=upstream_status,
                local_treatment=local_treatment,
            )
            if upstream_status == "reported":
                wrong_status, wrong_treatment = "verified", "base"
            else:
                wrong_status = "reported"
                wrong_treatment = "reported-hypothesis"
            mutated = entry.replace(
                f"- Upstream status: `{upstream_status}`",
                f"- Upstream status: `{wrong_status}`",
            ).replace(
                f"- Local treatment: `{local_treatment}`",
                f"- Local treatment: `{wrong_treatment}`",
            )
            with self.subTest(identifier=identifier, locator=locator):
                self.repo.write_record(
                    7643, base.replace(entry, mutated, 1)
                )
                errors = self.repo.errors()
                reconciled_fields = {
                    field
                    for field in ("Upstream status", "Local treatment")
                    if any(
                        f"source contract {identifier} field {field}" in error
                        for error in errors
                    )
                }
                self.assertEqual(reconciled_fields, {"Upstream status", "Local treatment"})

    def test_rfc7643_s00_binds_all_four_fields_for_every_source(self):
        base = rfc7643_s00_record()
        for (
            identifier,
            kind,
            locator,
            upstream_status,
            local_treatment,
        ) in RFC7643_SOURCE_CONTRACTS:
            entry = source_entry(
                identifier,
                kind=kind,
                locator=locator,
                upstream_status=upstream_status,
                local_treatment=local_treatment,
            )
            mutations = (
                (
                    "Kind",
                    kind,
                    "section" if kind == "document" else "document",
                ),
                ("Locator", locator, locator + "#section-99"),
                ("Upstream status", upstream_status, "unassessed"),
                ("Local treatment", local_treatment, "pending"),
            )
            for field, original, replacement in mutations:
                if original == replacement:
                    replacement = "base-rfc" if field == "Upstream status" else "base"
                with self.subTest(identifier=identifier, field=field):
                    mutated = entry.replace(
                        f"- {field}: `{original}`"
                        if field != "Locator"
                        else f"- Locator: {original}",
                        f"- {field}: `{replacement}`"
                        if field != "Locator"
                        else f"- Locator: {replacement}",
                        1,
                    )
                    self.repo.write_record(
                        7643, base.replace(entry, mutated, 1)
                    )
                    self.assert_error_contains(
                        f"source contract {identifier} field {field}"
                    )

    def test_rfc7643_source_contract_allows_reordering(self):
        text = rfc7643_s00_record()
        first_contract = RFC7643_SOURCE_CONTRACTS[0]
        last_contract = RFC7643_SOURCE_CONTRACTS[-1]
        first = source_entry(
            first_contract[0],
            kind=first_contract[1],
            locator=first_contract[2],
            upstream_status=first_contract[3],
            local_treatment=first_contract[4],
        )
        last = source_entry(
            last_contract[0],
            kind=last_contract[1],
            locator=last_contract[2],
            upstream_status=last_contract[3],
            local_treatment=last_contract[4],
        )
        marker = "\nSOURCE-CONTRACT-SWAP\n"
        text = text.replace(first, marker, 1).replace(last, first, 1)
        text = text.replace(marker, last, 1)
        self.repo.write_record(7643, text)
        self.assertEqual(self.repo.errors(), [])

    def test_rfc7643_candidate_payload_matches_frozen_122_id_oracle(self):
        contracts, errors = CHECKER.load_inventory_contracts(SCRIPT.parents[1])
        self.assertEqual(errors, [])
        contract = contracts[7643]
        self.assertEqual(len(RFC7643_CANDIDATE_REQUIREMENT_IDS), 122)
        self.assertEqual(
            contract.candidate_requirement_ids,
            RFC7643_CANDIDATE_REQUIREMENT_IDS,
        )
        self.assertEqual(contract.completion_requirement_ids, frozenset())
        self.assertEqual(
            CHECKER.REQUIREMENT_CATEGORIES,
            REQUIREMENT_CATEGORY_ORACLE,
        )
        present_categories = frozenset(
            category
            for card_contract in contract.present_card_contracts.values()
            for category in card_contract["Requirement categories"]
        )
        self.assertEqual(
            present_categories,
            REQUIREMENT_CATEGORY_ORACLE - {"bcp14"},
        )

    def test_completion_id_validation_detects_every_missing_candidate_id(self):
        path = self.repo.rfc_dir / "rfc7643.md"
        for identifier in RFC7643_CANDIDATE_REQUIREMENT_IDS:
            with self.subTest(identifier=identifier):
                errors = CHECKER.validate_completion_requirement_ids(
                    path,
                    7643,
                    set(RFC7643_CANDIDATE_REQUIREMENT_IDS - {identifier}),
                    RFC7643_CANDIDATE_REQUIREMENT_IDS,
                )
                self.assertEqual(len(errors), 1)
                self.assertIn(
                    f"missing denominator requirement ID: {identifier}",
                    errors[0],
                )

    def test_rfc7643_four_card_complete_promotion_fails_denominator_contract(self):
        path = self.repo.rfc_dir / "rfc7643.md"
        self.repo.write_record(7643, promoted_rfc7643_record(path))
        self.repo.sync_dashboard()
        self.assert_error_contains(
            "requires a separate human-reviewed completion denominator; "
            "candidate baseline rows cannot self-certify completion"
        )
        self.assertFalse(
            any(
                "missing denominator requirement ID: rfc7643-1.2-001" in error
                for error in self.repo.errors()
            )
        )

    def test_rfc7643_completion_rejects_fake_id_substitution(self):
        path = self.repo.rfc_dir / "rfc7643.md"
        text = promoted_rfc7643_record(path).replace(
            "### rfc7643-1.1-003",
            "### rfc7643-1.1-999",
            1,
        )
        text = re.sub(
            r"^- Content digest: `[0-9a-f]{64}`$",
            f"- Content digest: `{'0' * 64}`",
            text,
            count=1,
            flags=re.MULTILINE,
        )
        text = with_digest(path, 7643, text)
        self.repo.write_record(7643, text)
        self.repo.sync_dashboard()
        self.assert_error_contains(
            "expected present requirement ID is missing: rfc7643-1.1-003"
        )
        self.assert_error_contains(
            "requires a separate human-reviewed completion denominator"
        )

    def test_rfc7643_s00_requires_boundary_and_evidence_fields(self):
        for field in (
            "Applies when",
            "Owner",
            "Public API",
            "Implementation",
            "Tests",
            "Fixtures",
        ):
            with self.subTest(field=field):
                text = rfc7643_s00_record()
                text = re.sub(
                    rf"^- {re.escape(field)}:.*\n",
                    "",
                    text,
                    count=1,
                    flags=re.MULTILINE,
                )
                self.repo.write_record(7643, text)
                self.assert_error_contains(
                    f"rfc7643-1.1-001: missing required field {field!r}"
                )

    def test_rfc7643_s00_reports_stale_active_anchor_precisely(self):
        text = rfc7643_s00_record().replace(
            "../../scripts/check_rfc_traceability.py#L1",
            "../../scripts/check_rfc_traceability.py#L99",
            1,
        )
        self.repo.write_record(7643, text)
        self.assert_error_contains(
            "line locator #L99 is out of range for 1 lines"
        )

    def test_reviewed_or_complete_inventory_requires_audited_commit(self):
        reviewed = record(
            7642,
            inventory="reviewed",
            independent_review="complete",
            reviewer="Alice Reviewer",
            reviewed_at="2026-07-16T12:00:00Z",
            digest_algorithm="sha256",
            content_digest="0" * 64,
            manifest_assessment="reviewed",
            manifest_disposition="metadata",
            manifest_upstream_status="base-rfc",
            manifest_local_treatment="base",
        )
        reviewed = with_digest(
            self.repo.rfc_dir / "rfc7642.md",
            7642,
            reviewed,
        )
        self.repo.write_record(7642, reviewed)
        self.assert_error_contains(
            "reviewed normative inventory requires Audited implementation commit"
        )

        complete = record(
            7642,
            inventory="complete",
            errata="complete",
            implementation_audit="complete",
            independent_review="not-started",
            manifest_state="exhaustive",
            manifest_assessment="reviewed",
            manifest_disposition="inventory",
            manifest_upstream_status="base-rfc",
            manifest_local_treatment="base",
            audited_implementation_commit="a" * 40,
            requirement_count="1",
            percentage="0.0%",
        ) + card(7642, "rfc7642-1-001")
        self.repo.write_record(7642, complete)
        self.assert_error_contains(
            "a complete normative inventory requires Independent review: complete"
        )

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
            "front-matter": (
                "https://www.rfc-editor.org/rfc/"
                "rfc7642.html#name-status-of-this-memo"
            ),
            "section": (
                "https://www.rfc-editor.org/rfc/rfc7642.html#section-1"
            ),
            "appendix": (
                "https://www.rfc-editor.org/rfc/rfc7642.html#appendix-A"
            ),
            "back-matter": (
                "https://www.rfc-editor.org/rfc/"
                "rfc7642.html#name-authors-address"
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
            ("front-matter", "base-rfc", "base"),
            ("section", "base-rfc", "base"),
            ("appendix", "base-rfc", "base"),
            ("back-matter", "base-rfc", "base"),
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

    def test_complete_inventory_cannot_be_satisfied_by_a_fenced_card(self):
        text = add_manifest_entries(
            record(
                7642,
                inventory="complete",
                errata="complete",
                implementation_audit="complete",
                independent_review="complete",
                reviewer="Alice Reviewer",
                reviewed_at="2026-07-16T12:00:00Z",
                digest_algorithm="sha256",
                content_digest="0" * 64,
                requirement_count="0",
                percentage="unavailable",
                manifest_state="exhaustive",
                manifest_kind="section",
                manifest_locator="https://www.rfc-editor.org/rfc/rfc7642.html#section-1",
                manifest_assessment="reviewed",
                manifest_disposition="inventory",
                manifest_upstream_status="base-rfc",
                manifest_local_treatment="base",
            ),
            reviewed_errata_entries(7642),
        )
        text += "\n```markdown\n" + card(7642, "rfc7642-1-001") + "\n```\n"
        text = with_digest(self.repo.rfc_dir / "rfc7642.md", 7642, text)
        self.repo.write_record(7642, text)
        self.assert_error_contains(
            "a complete normative inventory must contain requirement cards"
        )

    def test_erratum_eids_are_bound_to_the_record_rfc_and_catalog(self):
        for eid, expected in (
            (4979, "is not cataloged for RFC 7642"),
            (999999, "is not cataloged for RFC 7642"),
        ):
            with self.subTest(eid=eid):
                entry = f"""
### source-rfc7642-002

- Kind: `erratum`
- Locator: https://www.rfc-editor.org/errata/eid{eid}
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: catalog binding regression
"""
                self.repo.write_record(
                    7642, add_manifest_entries(record(7642), entry)
                )
                self.assert_error_contains(expected)

    def test_complete_errata_review_requires_exact_catalog_reconciliation(self):
        missing = candidate_record(7642, errata="complete")
        self.repo.write_record(7642, missing)
        self.assert_error_contains(
            "complete Errata review is missing cataloged RFC 7642 EIDs"
        )

        valid = add_manifest_entries(
            candidate_record(7642, errata="complete"),
            reviewed_errata_entries(7642),
        )
        self.repo.write_record(7642, valid)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_complete_errata_review_accepts_an_empty_catalog_and_rejects_extras(self):
        valid = candidate_record(9865, errata="complete")
        self.repo.write_record(9865, valid)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

        extra = """
### source-rfc9865-002

- Kind: `erratum`
- Locator: https://www.rfc-editor.org/errata/eid7696
- Assessment: `reviewed`
- Disposition: `metadata`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: an EID from a different RFC must not reconcile
"""
        self.repo.write_record(9865, add_manifest_entries(valid, extra))
        self.assert_error_contains("is not cataloged for RFC 9865")
        self.assert_error_contains(
            "complete Errata review contains EIDs not cataloged for RFC 9865"
        )

    def test_legacy_records_fail_with_aggregated_actionable_errors(self):
        for rfc in CHECKER.RFC_IDS:
            text = record(rfc)
            for field in (
                "Source manifest",
                "Reviewer",
                "Reviewed at",
                "Digest algorithm",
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

    def test_card_accepts_an_exact_typed_cross_rfc_relationship(self):
        text = candidate_record(7642) + card(
            7642,
            "rfc7642-1-001",
            relationships=(
                "refines | RFC 7643 | "
                "https://www.rfc-editor.org/rfc/rfc7643.html#section-2"
            ),
        )
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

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
        self.assert_error_contains("active Implementation evidence requires a file plus #Lline")
        self.assert_error_contains("active Tests evidence requires a file plus #Lline")

    def test_existing_fixture_cannot_count_when_the_active_test_does_not_consume_it(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                coverage="complete",
                fixtures="[fixture](../../fixtures/example.json#L1)",
                notes="none",
            ),
        )
        self.assert_error_contains("does not consume fixture")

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
                        fixtures="[fixture](../../fixtures/example.json#L1)",
                        notes="none",
                    ),
                )
                self.assert_error_contains("does not consume fixture")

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
                fixtures="[fixture](../../fixtures/example.json#L1)",
                notes="none",
            ),
        )
        self.assert_error_contains("does not consume fixture")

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
                fixtures="[fixture](../../fixtures/example.json#L1)",
                notes="none",
            ),
        )
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_include_bytes_accepts_non_utf8_fixture_and_checks_byte_line_bounds(self):
        fixture = self.repo.root / "fixtures" / "example.json"
        fixture.write_bytes(b"\xff\n")
        (self.repo.root / "tests" / "trace.rs").write_text(
            'const EXAMPLE: &[u8] = include_bytes!("../fixtures/example.json");\n',
            encoding="utf-8",
        )
        text = candidate_record(7642) + card(
            7642,
            "rfc7642-1-001",
            coverage="complete",
            fixtures="[fixture](../../fixtures/example.json#L1)",
            notes="none",
        )
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

        self.repo.write_record(
            7642,
            text.replace(
                "../../fixtures/example.json#L1",
                "../../fixtures/example.json#L2",
            ),
        )
        self.assert_error_contains("line locator #L2 is out of range for 1 lines")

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
                        fixtures="[fixture](../../fixtures/example.json#L1)",
                        notes="none",
                    ),
                )
                self.assert_error_contains("does not consume fixture")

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
                tests="[tests](../../tests/trace.rs#L2)",
                fixtures="[fixture](../../fixtures/example.json#L1)",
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
                tests="[tests](../../tests/trace.rs#L2)",
                fixtures="[fixture](../../fixtures/example.json#L1)",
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

    def test_code_span_and_escaped_link_text_do_not_count_as_active_evidence(self):
        cases = {
            "code span": "`[code](../../src/lib.rs#L1)`",
            "escaped opener": r"\[code](../../src/lib.rs#L1)",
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
            implementation=r"\\[code](../../src/lib.rs#L1)",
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
                "- Implementation: [code](../../src/lib.rs#L1)",
                "- Implementation: evidence continues below\n"
                "  [code](../../src/lib.rs#L1)",
            )
        )
        self.repo.write_record(7642, continued)
        self.assertEqual(self.repo.errors(), [])

    def test_active_evidence_rejects_escape_and_out_of_range_line(self):
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                implementation="[escape](../../README.md#L1)",
                tests="[bad line](../../tests/trace.rs#L99)",
            ),
        )
        self.assert_error_contains("Implementation link")
        self.assert_error_contains("escapes or is outside")
        self.assert_error_contains("line locator #L99 is out of range")

    def test_active_evidence_rejects_symbol_locators_in_favor_of_exact_lines(self):
        (self.repo.root / "tests" / "trace.rs").write_text(
            "const TRACE_SYMBOL: &str = \"test\";\n", encoding="utf-8"
        )
        self.repo.write_record(
            7642,
            candidate_record(7642)
            + card(
                7642,
                "rfc7642-1-001",
                tests="[symbol](../../tests/trace.rs#symbol=TRACE_SYMBOL)",
            ),
        )
        self.assert_error_contains("requires a file plus #Lline locator")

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
        self.assert_error_contains("requirement count must be 'unavailable'")
        self.assert_error_contains("coverage percentage must be 'unavailable'")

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
                ),
                CHECKER.LocalLink(
                    path=(self.repo.rfc_dir / "TEMPLATE.md").resolve(),
                    fragment="L1",
                ),
            ],
        )

    def test_malformed_card_heading_is_not_ignored(self):
        self.repo.write_record(
            7642, record(7642) + "\n### rfc7642-2-01\n\n- Notes: malformed\n"
        )
        self.assert_error_contains("malformed requirement-card heading")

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

    def test_complete_inventory_requires_an_exhaustive_reconciled_manifest(self):
        text = record(
            7642,
            inventory="complete",
            errata="complete",
            implementation_audit="complete",
            independent_review="complete",
            requirement_count="1",
            percentage="0.0%",
        ) + card(7642, "rfc7642-1-001")
        self.repo.write_record(7642, text)
        self.assert_error_contains("complete normative inventory requires Source manifest: exhaustive")
        self.assert_error_contains("complete normative inventory requires every manifest entry to be reviewed")

    def test_complete_inventory_accepts_reviewed_grouped_document_surrogate(self):
        section_entry = """
### source-rfc7642-002

- Kind: `section`
- Locator: https://www.rfc-editor.org/rfc/rfc7642.html#section-1
- Assessment: `reviewed`
- Disposition: `inventory`
- Upstream status: `base-rfc`
- Local treatment: `base`
- Notes: reviewed inventory source with a matching requirement card
"""
        text = add_manifest_entries(
            record(
                7642,
                inventory="complete",
                errata="complete",
                implementation_audit="complete",
                independent_review="complete",
                reviewer="Alice Reviewer",
                reviewed_at="2026-07-16T12:00:00Z",
                digest_algorithm="sha256",
                content_digest="0" * 64,
                audited_implementation_commit="a" * 40,
                overall="complete",
                requirement_count="1",
                percentage="100.0%",
                manifest_state="exhaustive",
                manifest_assessment="reviewed",
                manifest_disposition="metadata",
                manifest_upstream_status="base-rfc",
                manifest_local_treatment="base",
            ),
            section_entry
            + errata_entries(
                7642,
                start=3,
                provenance=RFC7642_ERRATA_STATUS,
            ),
        ) + card(
            7642,
            "rfc7642-1-001",
            coverage="complete",
            notes="none",
        )
        text = text.replace(
            "- Notes: placeholder document entry pending a literal source inventory",
            "- Notes: Unanchored part | terminal disposition: Abstract | "
            "excluded-informative; Table of Contents | metadata; Status of This "
            "Memo | metadata; Copyright Notice | excluded-legal; Acknowledgments "
            "| excluded-informative; Authors' Addresses | excluded-informative. "
            "Independent review verified exhaustive grouped legacy non-inventory "
            "coverage.",
        )
        text = with_digest(self.repo.rfc_dir / "rfc7642.md", 7642, text)
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

    def test_reviewed_and_complete_stages_require_review_metadata(self):
        for inventory in ("reviewed", "complete"):
            with self.subTest(inventory=inventory):
                self.repo.write_record(7642, record(7642, inventory=inventory))
                errors = self.repo.errors()
                for field in ("Reviewer", "Reviewed at", "Digest algorithm", "Content digest"):
                    self.assertTrue(
                        any(f"{inventory} normative inventory requires {field}" in error for error in errors),
                        f"missing actionable {field} error in {errors!r}",
                    )

    def test_review_metadata_rejects_malformed_or_unsupported_digest_data(self):
        self.repo.write_record(
            7642,
            record(
                7642,
                inventory="reviewed",
                reviewer="x",
                reviewed_at="2026-07-16 12:00:00",
                digest_algorithm="md5",
                content_digest="ABC123",
            ),
        )
        self.assert_error_contains("Reviewer must identify a real reviewer")
        self.assert_error_contains("Reviewed at must be a strict UTC RFC3339 timestamp")
        self.assert_error_contains("Digest algorithm must be 'sha256'")
        self.assert_error_contains("Content digest must be 64 lowercase hexadecimal characters")

    def test_v1_canonical_digest_has_a_fixed_known_value(self):
        text = record(7642)
        digest = CHECKER.content_digest_for_text(
            self.repo.rfc_dir / "rfc7642.md", text, 7642
        )
        self.assertEqual(
            digest,
            "3b0717607473ce98a2cb3d09ab3bbbde2180e0fb8f20e3a573ac340127937c29",
        )

    def test_multiline_manifest_field_is_validated_and_invalidates_digest(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        text = candidate_record(
            7642,
            digest_algorithm="sha256",
            content_digest="0" * 64,
        )
        text = with_digest(path, 7642, text)
        mutated = text.replace(
            "- Notes: placeholder document entry pending a literal source inventory",
            "- Notes: placeholder document entry pending a literal source inventory\n"
            "  with a newly added continuation",
        )
        manifest, errors = CHECKER.source_manifest_entries(path, mutated)
        self.assertEqual(errors, [])
        self.assertEqual(
            manifest[0].fields["Notes"],
            "placeholder document entry pending a literal source inventory\n"
            "with a newly added continuation",
        )
        self.repo.write_record(7642, mutated)
        self.assert_error_contains(
            "Content digest does not match canonical v1 semantic content"
        )

    def test_multiline_card_field_invalidates_digest(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        text = candidate_record(
            7642,
            digest_algorithm="sha256",
            content_digest="0" * 64,
        ) + card(7642, "rfc7642-1-001")
        text = with_digest(path, 7642, text)
        mutated = text.replace(
            "- Summary: validate one independently testable behavior",
            "- Summary: validate one independently testable behavior\n"
            "  with a newly added semantic continuation",
        )
        cards, errors = CHECKER.requirement_cards(path, mutated)
        self.assertEqual(errors, [])
        self.assertEqual(
            cards[0].fields["Summary"],
            "validate one independently testable behavior\n"
            "with a newly added semantic continuation",
        )
        self.repo.write_record(7642, mutated)
        self.assert_error_contains(
            "Content digest does not match canonical v1 semantic content"
        )

    def test_blank_separated_card_continuation_participates_in_digest(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        original = (
            candidate_record(7642)
            + card(7642, "rfc7642-1-001").replace(
                "- Notes: remaining behavior is named",
                "- Notes: alpha\n\n  semantic continuation one",
            )
        )
        mutated = original.replace(
            "semantic continuation one", "semantic continuation two"
        )
        original_cards, original_errors = CHECKER.requirement_cards(path, original)
        self.assertEqual(original_errors, [])
        self.assertEqual(
            original_cards[0].fields["Notes"],
            "alpha\n\nsemantic continuation one",
        )
        self.assertNotEqual(
            CHECKER.content_digest_for_text(path, original, 7642),
            CHECKER.content_digest_for_text(path, mutated, 7642),
        )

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

    def test_review_digest_fails_after_a_card_mutation(self):
        path = self.repo.rfc_dir / "rfc7642.md"
        text = record(
            7642,
            inventory="reviewed",
            reviewer="Alice Reviewer",
            reviewed_at="2026-07-16T12:00:00Z",
            digest_algorithm="sha256",
            content_digest="0" * 64,
        ) + card(7642, "rfc7642-1-001")
        text = with_digest(path, 7642, text)
        self.repo.write_record(
            7642,
            text.replace(
                "validate one independently testable behavior",
                "mutated behavior after review",
            ),
        )
        self.assert_error_contains("Content digest does not match canonical v1 semantic content")

    def test_all_four_inventory_stages_have_valid_honest_records(self):
        cases = {
            "not-assessed": record(7642),
            "candidate": record(
                7642,
                inventory="candidate",
                manifest_assessment="candidate",
            ),
        }
        reviewed = record(
            7642,
            inventory="reviewed",
            independent_review="complete",
            reviewer="Alice Reviewer",
            reviewed_at="2026-07-16T12:00:00Z",
            digest_algorithm="sha256",
            content_digest="0" * 64,
            audited_implementation_commit="a" * 40,
            manifest_assessment="reviewed",
            manifest_disposition="metadata",
            manifest_upstream_status="base-rfc",
            manifest_local_treatment="base",
        )
        cases["reviewed"] = with_digest(
            self.repo.rfc_dir / "rfc7642.md", 7642, reviewed
        )
        complete = add_manifest_entries(
            record(
                7642,
                inventory="complete",
                errata="complete",
                implementation_audit="complete",
                independent_review="complete",
                reviewer="Alice Reviewer",
                reviewed_at="2026-07-16T12:00:00Z",
                digest_algorithm="sha256",
                content_digest="0" * 64,
                audited_implementation_commit="a" * 40,
                requirement_count="1",
                percentage="100.0%",
                manifest_state="exhaustive",
                manifest_kind="section",
                manifest_locator="https://www.rfc-editor.org/rfc/rfc7642.html#section-1",
                manifest_assessment="reviewed",
                manifest_disposition="inventory",
                manifest_upstream_status="base-rfc",
                manifest_local_treatment="base",
            ),
            reviewed_errata_entries(7642),
        ) + card(
            7642,
            "rfc7642-1-001",
            coverage="complete",
            notes="none",
        )
        cases["complete"] = with_digest(
            self.repo.rfc_dir / "rfc7642.md", 7642, complete
        )

        for inventory, text in cases.items():
            with self.subTest(inventory=inventory):
                self.repo.write_record(7642, text)
                self.repo.sync_dashboard()
                self.assertEqual(self.repo.errors(), [])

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
        text = add_manifest_entries(
            record(
                7642,
                inventory="complete",
                errata="complete",
                implementation_audit="complete",
                independent_review="complete",
                reviewer="Alice Reviewer",
                reviewed_at="2026-07-16T12:00:00Z",
                digest_algorithm="sha256",
                content_digest="0" * 64,
                audited_implementation_commit="a" * 40,
                overall="complete",
                requirement_count="1",
                percentage="100.0%",
                manifest_state="exhaustive",
                manifest_kind="section",
                manifest_locator="https://www.rfc-editor.org/rfc/rfc7642.html#section-1",
                manifest_assessment="reviewed",
                manifest_disposition="inventory",
                manifest_upstream_status="base-rfc",
                manifest_local_treatment="base",
            ),
            reviewed_errata_entries(7642),
        ) + card(7642, "rfc7642-1-001", coverage="complete", notes="none")
        text = with_digest(self.repo.rfc_dir / "rfc7642.md", 7642, text)
        self.repo.write_record(7642, text)
        self.repo.sync_dashboard()
        self.assertEqual(self.repo.errors(), [])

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
