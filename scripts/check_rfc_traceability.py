#!/usr/bin/env python3
"""Validate the structure of the checked-in SCIM RFC traceability records.

This checker prevents documentation drift. It does not determine semantic RFC
conformance; that requires the human inventory and review documented in
docs/rfcs/README.md.
"""

from __future__ import annotations

import argparse
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import re
import sys
from urllib.parse import unquote


RFC_IDS = (7642, 7643, 7644, 9865, 9944, 9967)
RFC_STATUS = {
    7642: "Informational",
    7643: "Proposed Standard",
    7644: "Proposed Standard",
    9865: "Proposed Standard",
    9944: "Proposed Standard",
    9967: "Proposed Standard",
}
SUPPORT_FILES = ("README.md", "TEMPLATE.md", "coverage.md")

REQUIRED_METADATA = (
    "Standard",
    "Status",
    "Official URL",
    "Full text",
    "Errata",
    "Normative inventory",
    "Errata review",
    "Implementation audit",
    "Independent review",
    "Overall coverage",
    "Requirement count",
    "Coverage percentage",
)
METADATA_RE = re.compile(r"^- ([A-Za-z ]+):\s*(.+?)\s*$", re.MULTILINE)
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
CARD_ID_RE = re.compile(
    r"rfc(?P<rfc>\d{4})-(?:\d+(?:\.\d+)*|appendix-[a-z0-9.]+)-\d{3}"
)
H3_RE = re.compile(r"^###\s+(.+?)\s*$", re.MULTILINE)
CARD_FIELD_RE = re.compile(r"^- ([A-Za-z ]+):\s*(.*)$", re.MULTILINE)
NUMERIC_PERCENT_RE = re.compile(r"(?<![\w.])[-+]?(?:\d+(?:\.\d+)?|\.\d+)\s*%")

AUDIT_VALUES = {
    "Normative inventory": {"incomplete", "complete"},
    "Errata review": {"not-started", "in-progress", "complete"},
    "Implementation audit": {"not-started", "initial", "in-progress", "complete"},
    "Independent review": {"not-started", "in-progress", "complete"},
    "Overall coverage": {"not-assessed", "partial", "missing", "complete"},
}
CARD_FIELDS = (
    "Source",
    "Original keyword",
    "Canonical level",
    "Applies when",
    "Owner",
    "Enforcement",
    "Coverage",
    "Summary",
    "Public API",
    "Implementation",
    "Tests",
    "Fixtures",
    "Notes",
)
KEYWORD_LEVELS = {
    "MUST": {"must"},
    "REQUIRED": {"must"},
    "SHALL": {"must"},
    "MUST NOT": {"must-not"},
    "SHALL NOT": {"must-not"},
    "SHOULD": {"should"},
    "RECOMMENDED": {"should"},
    "SHOULD NOT": {"should-not"},
    "NOT RECOMMENDED": {"should-not"},
    "MAY": {"may"},
    "OPTIONAL": {"may"},
    "NONE": {"unkeyed-normative", "definition"},
}
OWNERS = {"crate", "adapter", "deployment", "shared", "informational"}
ENFORCEMENT = {
    "compile-time",
    "parse",
    "validation",
    "operation",
    "serialization",
    "adapter-contract",
    "documentation",
}
COVERAGE = {"complete", "partial", "missing", "not-applicable"}


@dataclass(frozen=True)
class RequirementCard:
    identifier: str
    rfc: int
    fields: dict[str, str]
    source_file: Path


def strip_code(value: str) -> str:
    value = value.strip()
    if len(value) >= 2 and value.startswith("`") and value.endswith("`"):
        return value[1:-1].strip()
    return value


def metadata_entries(text: str) -> list[tuple[str, str]]:
    header = text.split("\n## ", 1)[0]
    return [(key, strip_code(value)) for key, value in METADATA_RE.findall(header)]


def metadata_for(text: str) -> dict[str, str]:
    return dict(metadata_entries(text))


def requirement_cards(path: Path, text: str) -> tuple[list[RequirementCard], list[str]]:
    headings = list(H3_RE.finditer(text))
    cards: list[RequirementCard] = []
    errors: list[str] = []
    for index, heading in enumerate(headings):
        title = heading.group(1)
        if not title.lower().startswith("rfc"):
            continue
        match = CARD_ID_RE.fullmatch(title)
        if match is None:
            errors.append(f"{path}: malformed requirement-card heading {title!r}")
            continue

        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        body = text[heading.end() : end]
        entries = CARD_FIELD_RE.findall(body)
        counts = Counter(key for key, _ in entries)
        for field, count in sorted(counts.items()):
            if count > 1:
                errors.append(f"{path}: {title}: duplicate field {field!r}")
            if field not in CARD_FIELDS:
                errors.append(f"{path}: {title}: unknown field {field!r}")
        fields = {key: value.strip() for key, value in entries}
        cards.append(
            RequirementCard(
                identifier=title,
                rfc=int(match.group("rfc")),
                fields=fields,
                source_file=path,
            )
        )
    return cards, errors


def local_link_targets(source: Path, text: str) -> list[Path]:
    targets: list[Path] = []
    for raw in LINK_RE.findall(text):
        target = raw.strip().strip("<>").split(maxsplit=1)[0]
        target = unquote(target.split("#", 1)[0])
        if not target or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
            continue
        targets.append((source.parent / target).resolve())
    return targets


def is_within(path: Path, directory: Path) -> bool:
    return path == directory or directory in path.parents


def has_local_link_under(source: Path, value: str, directories: tuple[Path, ...]) -> bool:
    return any(
        any(is_within(target, directory.resolve()) for directory in directories)
        for target in local_link_targets(source, value)
    )


def has_explicit_none_reason(value: str) -> bool:
    normalized = strip_code(value).strip().lower()
    return normalized.startswith("none — ") or normalized.startswith("none - ")


def has_concrete_reason(value: str) -> bool:
    return strip_code(value).strip().lower() not in {"", "none", "n/a", "not applicable"}


def validate_card(card: RequirementCard, expected_rfc: int, root: Path) -> list[str]:
    errors: list[str] = []
    label = f"{card.source_file}: {card.identifier}"
    if card.rfc != expected_rfc:
        errors.append(f"{label}: ID belongs to RFC {card.rfc}, expected RFC {expected_rfc}")

    for field in CARD_FIELDS:
        if not card.fields.get(field, "").strip():
            errors.append(f"{label}: missing required field {field!r}")
    if any(field not in card.fields or not card.fields[field].strip() for field in CARD_FIELDS):
        return errors

    source = strip_code(card.fields["Source"])
    source_pattern = re.compile(
        rf"https://www\.rfc-editor\.org/rfc/rfc{expected_rfc}\.html#"
        r"(?:section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+)"
    )
    if source_pattern.fullmatch(source) is None:
        errors.append(f"{label}: Source must be an exact section/appendix URL in RFC {expected_rfc}")

    keyword = strip_code(card.fields["Original keyword"]).upper()
    level = strip_code(card.fields["Canonical level"]).lower()
    allowed_levels = KEYWORD_LEVELS.get(keyword)
    if allowed_levels is None:
        errors.append(f"{label}: invalid Original keyword {keyword!r}")
    elif level not in allowed_levels:
        errors.append(
            f"{label}: canonical level {level!r} does not match original keyword {keyword!r}"
        )

    owner = strip_code(card.fields["Owner"]).lower()
    if owner not in OWNERS:
        errors.append(f"{label}: invalid Owner {owner!r}")

    enforcement_values = {
        strip_code(item).lower()
        for item in re.split(r"\s*,\s*", card.fields["Enforcement"])
        if item.strip()
    }
    invalid_enforcement = enforcement_values - ENFORCEMENT
    if not enforcement_values or invalid_enforcement:
        errors.append(
            f"{label}: invalid Enforcement value(s) {sorted(invalid_enforcement or enforcement_values)!r}"
        )

    coverage = strip_code(card.fields["Coverage"]).lower()
    if coverage not in COVERAGE:
        errors.append(f"{label}: invalid Coverage {coverage!r}")
        return errors

    if level == "definition" and coverage != "not-applicable":
        errors.append(f"{label}: definition cards must use not-applicable obligation coverage")

    if coverage in {"partial", "missing", "not-applicable"} and not has_concrete_reason(
        card.fields["Notes"]
    ):
        errors.append(f"{label}: {coverage} coverage requires a concrete Notes reason")

    if coverage in {"complete", "partial"}:
        evidence_rules = {
            "Implementation": (root / "src",),
            "Tests": (root / "tests",),
        }
        for field, directories in evidence_rules.items():
            if not has_local_link_under(card.source_file, card.fields[field], directories):
                errors.append(
                    f"{label}: {coverage} coverage requires a local {field} link under {directories[0]}"
                )

        public_api = card.fields["Public API"]
        public_api_dirs = (
            root / "src",
            root / "docs" / "reference" / "public-api",
            root / "docs" / "guides",
        )
        if not has_local_link_under(card.source_file, public_api, public_api_dirs) and not (
            has_explicit_none_reason(public_api)
        ):
            errors.append(
                f"{label}: {coverage} coverage requires a Public API link under src/docs reference or 'none — reason'"
            )

        fixtures = card.fields["Fixtures"]
        if not has_local_link_under(
            card.source_file, fixtures, (root / "fixtures",)
        ) and not has_explicit_none_reason(fixtures):
            errors.append(
                f"{label}: {coverage} coverage requires a Fixtures link under fixtures/ or 'none — reason'"
            )

    return errors


def expected_coverage_percentage(cards: list[RequirementCard]) -> str:
    applicable: list[str] = []
    for card in cards:
        level = strip_code(card.fields.get("Canonical level", "")).lower()
        coverage = strip_code(card.fields.get("Coverage", "")).lower()
        if level == "definition" or coverage == "not-applicable":
            continue
        if coverage in {"complete", "partial", "missing"}:
            applicable.append(coverage)
    if not applicable:
        return "unavailable"
    complete = sum(coverage == "complete" for coverage in applicable)
    return f"{100 * complete / len(applicable):.1f}%"


def dashboard_rows(path: Path) -> tuple[dict[int, list[str]], list[str]]:
    rows: dict[int, list[str]] = {}
    errors: list[str] = []
    if not path.is_file():
        return rows, errors
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| [RFC "):
            continue
        cells = [cell.strip() for cell in line.split("|")[1:-1]]
        if len(cells) != 8:
            errors.append(f"{path}: RFC dashboard row must contain 8 columns: {line}")
            continue
        match = re.fullmatch(r"\[RFC (\d{4})\]\(rfc\1\.md\)", cells[0])
        if match is None:
            errors.append(f"{path}: malformed RFC dashboard link {cells[0]!r}")
            continue
        rfc = int(match.group(1))
        if rfc in rows:
            errors.append(f"{path}: duplicate RFC {rfc} dashboard row")
        rows[rfc] = cells
    return rows, errors


def check_public_percentage_claims(
    root: Path, metadata_by_rfc: dict[int, dict[str, str]]
) -> list[str]:
    errors: list[str] = []
    structured_claim_files = {
        root / "docs" / "rfcs" / f"rfc{rfc}.md" for rfc in metadata_by_rfc
    }
    structured_claim_files.add(root / "docs" / "rfcs" / "coverage.md")
    public_markdown = set(root.glob("*.md"))
    public_markdown.update((root / "docs").rglob("*.md"))
    for path in sorted(public_markdown - structured_claim_files):
        text = path.read_text(encoding="utf-8")
        if "%" in text:
            errors.append(
                f"{path}: unstructured percentage signs are not allowed; publish RFC coverage only in canonical metadata and the synchronized dashboard"
            )

    for rfc, metadata in metadata_by_rfc.items():
        path = root / "docs" / "rfcs" / f"rfc{rfc}.md"
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        actual = Counter(NUMERIC_PERCENT_RE.findall(text))
        percentage = metadata.get("Coverage percentage")
        expected = Counter()
        if percentage and percentage != "unavailable":
            expected[percentage] = 1
        unparsed_signs = text.count("%") - sum(actual.values())
        if actual != expected or unparsed_signs:
            errors.append(
                f"{path}: percentage tokens {dict(actual)!r} with {unparsed_signs} unparsed sign(s) must exactly match canonical Coverage percentage {dict(expected)!r}"
            )

    dashboard_path = root / "docs" / "rfcs" / "coverage.md"
    if dashboard_path.is_file():
        text = dashboard_path.read_text(encoding="utf-8")
        actual = Counter(NUMERIC_PERCENT_RE.findall(text))
        expected = Counter(
            metadata["Coverage percentage"]
            for metadata in metadata_by_rfc.values()
            if metadata.get("Coverage percentage") not in {None, "unavailable"}
        )
        unparsed_signs = text.count("%") - sum(actual.values())
        if actual != expected or unparsed_signs:
            errors.append(
                f"{dashboard_path}: percentage tokens {dict(actual)!r} with {unparsed_signs} unparsed sign(s) must exactly match synchronized RFC percentages {dict(expected)!r}"
            )
    return errors


def check_repository(root: Path) -> list[str]:
    root = root.resolve()
    rfc_dir = root / "docs" / "rfcs"
    errors: list[str] = []

    if not rfc_dir.is_dir():
        return [f"missing RFC traceability directory: {rfc_dir}"]

    for filename in SUPPORT_FILES:
        if not (rfc_dir / filename).is_file():
            errors.append(f"missing RFC support file: {rfc_dir / filename}")

    expected_paths = {rfc_dir / f"rfc{rfc}.md" for rfc in RFC_IDS}
    actual_paths = set(rfc_dir.glob("rfc[0-9][0-9][0-9][0-9].md"))
    for path in sorted(expected_paths - actual_paths):
        errors.append(f"missing RFC record: {path}")
    for path in sorted(actual_paths - expected_paths):
        errors.append(f"unexpected RFC record: {path}")

    seen_ids: dict[str, Path] = {}
    metadata_by_rfc: dict[int, dict[str, str]] = {}

    for rfc in RFC_IDS:
        path = rfc_dir / f"rfc{rfc}.md"
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        entries = metadata_entries(text)
        metadata = dict(entries)
        metadata_by_rfc[rfc] = metadata

        counts = Counter(key for key, _ in entries)
        for key, count in sorted(counts.items()):
            if count > 1:
                errors.append(f"{path}: duplicate metadata field {key!r}")
            if key not in REQUIRED_METADATA:
                errors.append(f"{path}: unknown metadata field {key!r}")
        for key in REQUIRED_METADATA:
            if key not in metadata:
                errors.append(f"{path}: missing metadata field {key!r}")

        expected_metadata = {
            "Standard": f"RFC {rfc}",
            "Status": RFC_STATUS[rfc],
            "Official URL": f"https://www.rfc-editor.org/info/rfc{rfc}",
            "Full text": f"https://www.rfc-editor.org/rfc/rfc{rfc}.html",
            "Errata": f"https://www.rfc-editor.org/errata/rfc{rfc}",
        }
        for key, expected in expected_metadata.items():
            value = metadata.get(key)
            if value is not None and value != expected:
                errors.append(f"{path}: {key} must be {expected!r}, found {value!r}")

        for key, allowed in AUDIT_VALUES.items():
            value = metadata.get(key)
            if value is not None and value not in allowed:
                errors.append(f"{path}: invalid {key} value {value!r}; expected one of {sorted(allowed)}")

        cards, card_parse_errors = requirement_cards(path, text)
        errors.extend(card_parse_errors)
        for card in cards:
            previous = seen_ids.get(card.identifier)
            if previous is not None:
                errors.append(
                    f"{path}: duplicate requirement ID {card.identifier!r}; first defined in {previous}"
                )
            else:
                seen_ids[card.identifier] = path
            errors.extend(validate_card(card, rfc, root))

        inventory = metadata.get("Normative inventory")
        requirement_count = metadata.get("Requirement count")
        percentage = metadata.get("Coverage percentage")
        if inventory == "incomplete":
            if requirement_count is not None and requirement_count != "unavailable":
                errors.append(
                    f"{path}: requirement count must be 'unavailable' while the normative inventory is incomplete"
                )
            if percentage is not None and percentage != "unavailable":
                errors.append(
                    f"{path}: coverage percentage must be 'unavailable' while the normative inventory is incomplete"
                )
        elif inventory == "complete":
            if not cards:
                errors.append(f"{path}: a complete normative inventory must contain requirement cards")
            for gate in ("Errata review", "Implementation audit", "Independent review"):
                if metadata.get(gate) != "complete":
                    errors.append(f"{path}: a complete normative inventory requires {gate}: complete")
            if requirement_count != str(len(cards)):
                errors.append(
                    f"{path}: Requirement count must equal the {len(cards)} parsed requirement cards"
                )
            expected_percentage = expected_coverage_percentage(cards)
            if percentage != expected_percentage:
                errors.append(
                    f"{path}: Coverage percentage must be calculated as {expected_percentage!r}, found {percentage!r}"
                )

        if metadata.get("Overall coverage") == "complete":
            for gate in (
                "Normative inventory",
                "Errata review",
                "Implementation audit",
                "Independent review",
            ):
                if metadata.get(gate) != "complete":
                    errors.append(f"{path}: overall complete coverage requires {gate}: complete")
            non_complete = [
                card.identifier
                for card in cards
                if strip_code(card.fields.get("Canonical level", "")).lower() != "definition"
                and strip_code(card.fields.get("Coverage", "")).lower()
                not in {"complete", "not-applicable"}
            ]
            if non_complete:
                errors.append(
                    f"{path}: overall complete coverage has non-complete requirements: {', '.join(non_complete)}"
                )

    dashboard_path = rfc_dir / "coverage.md"
    dashboard, dashboard_errors = dashboard_rows(dashboard_path)
    errors.extend(dashboard_errors)
    for rfc in RFC_IDS:
        cells = dashboard.get(rfc)
        metadata = metadata_by_rfc.get(rfc)
        if cells is None:
            errors.append(f"{dashboard_path}: missing RFC {rfc} dashboard row")
            continue
        if metadata is None:
            continue
        dashboard_values = {
            "Overall coverage": strip_code(cells[2]),
            "Normative inventory": strip_code(cells[3]),
            "Errata review": strip_code(cells[4]),
            "Independent review": strip_code(cells[5]),
            "Requirement count": strip_code(cells[6]),
            "Coverage percentage": strip_code(cells[7]),
        }
        for key, value in dashboard_values.items():
            if value != metadata.get(key):
                errors.append(
                    f"{dashboard_path}: RFC {rfc} {key} is {value!r}, expected {metadata.get(key)!r}"
                )
    for rfc in sorted(set(dashboard) - set(RFC_IDS)):
        errors.append(f"{dashboard_path}: unexpected RFC {rfc} dashboard row")

    for source in sorted(rfc_dir.glob("*.md")):
        text = source.read_text(encoding="utf-8")
        for target in local_link_targets(source, text):
            if not target.exists():
                errors.append(f"{source}: broken local link target {target}")

    errors.extend(check_public_percentage_claims(root, metadata_by_rfc))
    return errors


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="repository root (default: parent of scripts/)",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    errors = check_repository(args.root)
    if errors:
        print("RFC traceability structure is invalid:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        print(
            "This check is structural only; passing it does not prove semantic RFC conformance.",
            file=sys.stderr,
        )
        return 1

    print("RFC traceability structure is valid.")
    print("Structural validation only; semantic RFC conformance still requires human audit.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
