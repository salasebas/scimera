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
from datetime import datetime
import hashlib
import json
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit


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
    "Source manifest",
    "Normative inventory",
    "Errata review",
    "Implementation audit",
    "Independent review",
    "Reviewer",
    "Reviewed at",
    "Digest algorithm",
    "Content digest",
    "Overall coverage",
    "Requirement count",
    "Coverage percentage",
)
METADATA_RE = re.compile(r"^- ([A-Za-z ]+):\s*(.+?)\s*$", re.MULTILINE)
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
CARD_ID_RE = re.compile(
    r"rfc(?P<rfc>\d{4})-(?:\d+(?:\.\d+)*|appendix-[a-z0-9.]+)-\d{3}"
)
MANIFEST_ID_RE = re.compile(r"source-rfc(?P<rfc>\d{4})-\d{3}")
H3_RE = re.compile(r"^###\s+(.+?)\s*$", re.MULTILINE)
CARD_FIELD_RE = re.compile(r"^- ([A-Za-z][A-Za-z -]*):\s*(.*)$", re.MULTILINE)
NUMERIC_PERCENT_RE = re.compile(r"(?<![\w.])[-+]?(?:\d+(?:\.\d+)?|\.\d+)\s*%")

AUDIT_VALUES = {
    "Source manifest": {"non-exhaustive", "exhaustive"},
    "Normative inventory": {"not-assessed", "candidate", "reviewed", "complete"},
    "Errata review": {"not-started", "in-progress", "complete"},
    "Implementation audit": {"not-started", "initial", "in-progress", "complete"},
    "Independent review": {"not-started", "in-progress", "complete"},
    "Overall coverage": {"not-assessed", "partial", "missing", "complete"},
}
MANIFEST_FIELDS = ("Kind", "Locator", "Assessment", "Disposition", "Notes")
MANIFEST_KINDS = {
    "document",
    "front-matter",
    "section",
    "appendix",
    "back-matter",
    "erratum",
    "normative-reference",
    "informative-reference",
}
MANIFEST_ASSESSMENTS = {"unassessed", "candidate", "reviewed"}
MANIFEST_DISPOSITIONS = {
    "pending",
    "inventory",
    "metadata",
    "excluded-legal",
    "excluded-informative",
    "reference",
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
    "Cross-RFC relationships",
    "Evidence status",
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
EVIDENCE_STATUS = {"planned", "active"}
RELATION_TYPES = {
    "constrains",
    "delegates-to",
    "depends-on",
    "implements",
    "refines",
    "reinforces",
    "related",
    "supersedes",
}
PLACEHOLDER_REVIEW_VALUES = {
    "",
    "unavailable",
    "none",
    "n/a",
    "not-applicable",
    "not-started",
    "placeholder",
    "tbd",
    "todo",
    "unknown",
}


@dataclass(frozen=True)
class RequirementCard:
    identifier: str
    rfc: int
    fields: dict[str, str]
    source_file: Path


@dataclass(frozen=True)
class SourceManifestEntry:
    identifier: str
    rfc: int
    fields: dict[str, str]
    source_file: Path


@dataclass(frozen=True)
class LocalLink:
    path: Path
    fragment: str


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


def source_manifest_entries(
    path: Path, text: str
) -> tuple[list[SourceManifestEntry], list[str]]:
    headings = list(H3_RE.finditer(text))
    entries_out: list[SourceManifestEntry] = []
    errors: list[str] = []
    for index, heading in enumerate(headings):
        title = heading.group(1)
        if not title.lower().startswith("source-"):
            continue
        match = MANIFEST_ID_RE.fullmatch(title)
        if match is None:
            errors.append(f"{path}: malformed source-manifest heading {title!r}")
            continue
        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        body = text[heading.end() : end]
        parsed = CARD_FIELD_RE.findall(body)
        counts = Counter(key for key, _ in parsed)
        for field, count in sorted(counts.items()):
            if count > 1:
                errors.append(f"{path}: {title}: duplicate field {field!r}")
            if field not in MANIFEST_FIELDS:
                errors.append(f"{path}: {title}: unknown field {field!r}")
        fields = {key: value.strip() for key, value in parsed}
        entries_out.append(
            SourceManifestEntry(
                identifier=title,
                rfc=int(match.group("rfc")),
                fields=fields,
                source_file=path,
            )
        )
    return entries_out, errors


def canonical_semantic_content(
    rfc: int,
    metadata: dict[str, str],
    manifest: list[SourceManifestEntry],
    cards: list[RequirementCard],
) -> bytes:
    """Serialize parsed v1 traceability semantics reproducibly for review."""

    payload = {
        "cards": [
            {
                "fields": dict(sorted(card.fields.items())),
                "id": card.identifier,
                "rfc": card.rfc,
            }
            for card in sorted(cards, key=lambda item: item.identifier)
        ],
        "manifest": [
            {
                "fields": dict(sorted(entry.fields.items())),
                "id": entry.identifier,
                "rfc": entry.rfc,
            }
            for entry in sorted(manifest, key=lambda item: item.identifier)
        ],
        "metadata": {
            key: value
            for key, value in sorted(metadata.items())
            if key not in {"Digest algorithm", "Content digest"}
        },
        "rfc": rfc,
        "version": 1,
    }
    serialized = json.dumps(
        payload, ensure_ascii=False, separators=(",", ":"), sort_keys=True
    )
    return f"scimera-rfc-traceability-v1\n{serialized}".encode("utf-8")


def content_digest_for_text(path: Path, text: str, rfc: int) -> str:
    metadata = metadata_for(text)
    manifest, _ = source_manifest_entries(path, text)
    cards, _ = requirement_cards(path, text)
    return hashlib.sha256(
        canonical_semantic_content(rfc, metadata, manifest, cards)
    ).hexdigest()


def validate_manifest_entry(entry: SourceManifestEntry, expected_rfc: int) -> list[str]:
    errors: list[str] = []
    label = f"{entry.source_file}: {entry.identifier}"
    if entry.rfc != expected_rfc:
        errors.append(
            f"{label}: ID belongs to RFC {entry.rfc}, expected RFC {expected_rfc}"
        )
    for field in MANIFEST_FIELDS:
        if not entry.fields.get(field, "").strip():
            errors.append(f"{label}: missing required field {field!r}")
    if any(
        field not in entry.fields or not entry.fields[field].strip()
        for field in MANIFEST_FIELDS
    ):
        return errors

    kind = strip_code(entry.fields["Kind"]).lower()
    if kind not in MANIFEST_KINDS:
        errors.append(
            f"{label}: invalid Kind {kind!r}; expected one of {sorted(MANIFEST_KINDS)}"
        )
    locator = strip_code(entry.fields["Locator"])
    if not is_exact_manifest_locator(locator, expected_rfc, kind):
        errors.append(
            f"{label}: Locator must be an exact official RFC {expected_rfc} locator for Kind {kind!r}"
        )
    assessment = strip_code(entry.fields["Assessment"]).lower()
    if assessment not in MANIFEST_ASSESSMENTS:
        errors.append(
            f"{label}: invalid Assessment {assessment!r}; expected one of {sorted(MANIFEST_ASSESSMENTS)}"
        )
    disposition = strip_code(entry.fields["Disposition"]).lower()
    if disposition not in MANIFEST_DISPOSITIONS:
        errors.append(
            f"{label}: invalid Disposition {disposition!r}; expected one of {sorted(MANIFEST_DISPOSITIONS)}"
        )
    if not has_concrete_reason(entry.fields["Notes"]):
        errors.append(f"{label}: Notes must contain a concrete assessment note")
    return errors


def normalized_official_locator(value: str) -> str:
    parsed = urlsplit(unquote(strip_code(value)))
    scheme = parsed.scheme.lower()
    host = parsed.netloc.lower()
    path = parsed.path.rstrip("/") or "/"
    return f"{scheme}://{host}{path}" + (f"#{parsed.fragment}" if parsed.fragment else "")


def is_exact_manifest_locator(locator: str, rfc: int, kind: str) -> bool:
    parsed = urlsplit(unquote(strip_code(locator)))
    if parsed.query or parsed.username is not None or parsed.password is not None:
        return False
    normalized = normalized_official_locator(locator)
    document = f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    if kind == "document":
        return normalized == document
    if kind == "section":
        return re.fullmatch(re.escape(document) + r"#section-[A-Za-z0-9.]+", normalized) is not None
    if kind == "appendix":
        return re.fullmatch(re.escape(document) + r"#appendix-[A-Za-z0-9.]+", normalized) is not None
    if kind == "erratum":
        return re.fullmatch(
            r"https://www\.rfc-editor\.org/errata/eid[1-9]\d*", normalized
        ) is not None
    if kind in {
        "front-matter",
        "back-matter",
        "normative-reference",
        "informative-reference",
    }:
        return re.fullmatch(
            re.escape(document) + r"#(?:name-[a-z0-9.-]+|section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+)",
            normalized,
        ) is not None
    return False


def local_link_targets(source: Path, text: str) -> list[Path]:
    targets: list[Path] = []
    for raw in LINK_RE.findall(text):
        target = raw.strip().strip("<>").split(maxsplit=1)[0]
        target = unquote(target.split("#", 1)[0])
        if not target or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
            continue
        targets.append((source.parent / target).resolve())
    return targets


def local_links(source: Path, text: str) -> list[LocalLink]:
    links: list[LocalLink] = []
    for raw in LINK_RE.findall(text):
        target = raw.strip().strip("<>").split(maxsplit=1)[0]
        decoded = unquote(target)
        if not decoded or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", decoded):
            continue
        path_text, separator, fragment = decoded.partition("#")
        links.append(
            LocalLink(
                path=(source.parent / path_text).resolve(),
                fragment=fragment if separator else "",
            )
        )
    return links


def is_within(path: Path, directory: Path) -> bool:
    return path == directory or directory in path.parents


def has_concrete_reason(value: str) -> bool:
    return strip_code(value).strip().lower() not in {"", "none", "n/a", "not applicable"}


def is_structured_none(value: str) -> bool:
    return (
        re.fullmatch(
            r"none \[(?P<code>[a-z][a-z0-9-]*)\]:\s*(?P<reason>\S(?:.*\S)?)",
            strip_code(value).strip(),
        )
        is not None
    )


def validate_cross_rfc_relationships(
    value: str, source_rfc: int, label: str
) -> list[str]:
    errors: list[str] = []
    normalized = strip_code(value).strip()
    if is_structured_none(normalized):
        return errors
    if normalized.lower().startswith("none"):
        return [
            f"{label}: Cross-RFC relationships none value must use 'none [reason-code]: concrete prose'"
        ]

    seen: set[tuple[str, int, str]] = set()
    for raw_relation in re.split(r"\s*;\s*", normalized):
        parts = [part.strip() for part in raw_relation.split("|")]
        if len(parts) != 3:
            errors.append(
                f"{label}: each Cross-RFC relationship must use 'type | RFC NNNN | exact official locator'"
            )
            continue
        relation_type, target_label, locator = parts
        if relation_type not in RELATION_TYPES:
            errors.append(
                f"{label}: invalid Cross-RFC relationship type {relation_type!r}; expected one of {sorted(RELATION_TYPES)}"
            )
        target_match = re.fullmatch(r"RFC (\d{4})", target_label)
        if target_match is None:
            errors.append(
                f"{label}: Cross-RFC relationship target must use 'RFC NNNN', found {target_label!r}"
            )
            continue
        target_rfc = int(target_match.group(1))
        if target_rfc == source_rfc:
            errors.append(
                f"{label}: Cross-RFC relationship target RFC must differ from RFC {source_rfc}"
            )
        locator_pattern = re.compile(
            rf"https://www\.rfc-editor\.org/rfc/rfc{target_rfc}\.html#"
            r"(?:section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+)"
        )
        if locator_pattern.fullmatch(locator) is None:
            errors.append(
                f"{label}: Cross-RFC relationship to RFC {target_rfc} requires an exact matching section/appendix locator"
            )
            continue
        relation = (relation_type, target_rfc, normalized_official_locator(locator))
        if relation in seen:
            errors.append(
                f"{label}: duplicate Cross-RFC relationship tuple {relation!r}"
            )
        seen.add(relation)
    return errors


def exact_locator_error(path: Path, fragment: str) -> str | None:
    if not path.is_file():
        return "target must be an existing file, not a directory"
    line_match = re.fullmatch(r"L([1-9]\d*)", fragment)
    if line_match is not None:
        requested = int(line_match.group(1))
        line_count = len(path.read_text(encoding="utf-8").splitlines())
        if requested > line_count:
            return f"line locator #{fragment} is out of range for {line_count} lines"
        return None
    return "requires a file plus #Lline locator"


def validate_evidence_value(
    card: RequirementCard,
    field: str,
    allowed_directories: tuple[Path, ...],
    require_exact: bool,
) -> tuple[list[LocalLink], list[str]]:
    value = card.fields[field]
    label = f"{card.source_file}: {card.identifier}"
    if is_structured_none(value):
        return [], []
    if strip_code(value).strip().lower().startswith("none"):
        return [], [
            f"{label}: {field} none value must use 'none [reason-code]: concrete prose'"
        ]
    links = local_links(card.source_file, value)
    if not links:
        return [], [
            f"{label}: {field} must contain a category-correct local link or structured none reason"
        ]

    valid_links: list[LocalLink] = []
    errors: list[str] = []
    resolved_directories = tuple(directory.resolve() for directory in allowed_directories)
    for link in links:
        if not any(is_within(link.path, directory) for directory in resolved_directories):
            errors.append(
                f"{label}: {field} link {link.path} escapes or is outside the allowed evidence category"
            )
            continue
        if not link.path.exists():
            errors.append(f"{label}: {field} link target does not exist: {link.path}")
            continue
        if require_exact:
            locator_error = exact_locator_error(link.path, link.fragment)
            if locator_error is not None:
                errors.append(f"{label}: active {field} evidence {locator_error}")
                continue
        elif not link.path.is_file():
            errors.append(
                f"{label}: {field} link target must be a file, not a directory: {link.path}"
            )
            continue
        valid_links.append(link)
    return valid_links, errors


def without_rust_comments(text: str) -> str:
    text = re.sub(
        r"/\*.*?\*/",
        lambda match: "\n" * match.group(0).count("\n"),
        text,
        flags=re.DOTALL,
    )
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def test_locator_consumes_fixture(test: LocalLink, fixture: LocalLink) -> bool:
    line_match = re.fullmatch(r"L([1-9]\d*)", test.fragment)
    if line_match is None:
        return False
    lines = without_rust_comments(
        test.path.read_text(encoding="utf-8")
    ).splitlines()
    line_index = int(line_match.group(1)) - 1
    if line_index >= len(lines):
        return False

    snippet_lines = lines[line_index : line_index + 8]
    snippet = "\n".join(snippet_lines)
    first_line_length = len(snippet_lines[0])
    consumer = re.search(
        r"\binclude_(?:str|bytes)!\s*\(\s*\"([^\"\r\n]+)\"\s*\)",
        snippet,
    )
    if consumer is None or consumer.start() > first_line_length:
        return False
    consumed_path = (test.path.parent / consumer.group(1)).resolve()
    return consumed_path == fixture.path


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

    evidence_status = strip_code(card.fields["Evidence status"]).lower()
    if evidence_status not in EVIDENCE_STATUS:
        errors.append(f"{label}: invalid Evidence status {evidence_status!r}")

    errors.extend(
        validate_cross_rfc_relationships(
            card.fields["Cross-RFC relationships"], expected_rfc, label
        )
    )

    if level == "definition" and coverage != "not-applicable":
        errors.append(f"{label}: definition cards must use not-applicable obligation coverage")

    if coverage in {"partial", "missing", "not-applicable"} and not has_concrete_reason(
        card.fields["Notes"]
    ):
        errors.append(f"{label}: {coverage} coverage requires a concrete Notes reason")

    if coverage in {"complete", "partial"} and evidence_status != "active":
        errors.append(
            f"{label}: {coverage} coverage requires Evidence status active; planned links are not evidence"
        )

    require_exact = evidence_status == "active"
    evidence_rules = {
        "Public API": (
            root / "src",
            root / "docs" / "reference" / "public-api",
            root / "docs" / "guides",
        ),
        "Implementation": (root / "src",),
        "Tests": (root / "tests",),
        "Fixtures": (root / "fixtures",),
    }
    validated_evidence: dict[str, list[LocalLink]] = {}
    for field, directories in evidence_rules.items():
        paths, evidence_errors = validate_evidence_value(
            card, field, directories, require_exact
        )
        validated_evidence[field] = paths
        errors.extend(evidence_errors)

    if coverage in {"complete", "partial"}:
        for field in ("Implementation", "Tests"):
            if not validated_evidence[field]:
                errors.append(
                    f"{label}: {coverage} coverage requires exact active {field} evidence"
                )
        for fixture in validated_evidence["Fixtures"]:
            if not any(
                test_locator_consumes_fixture(test, fixture)
                for test in validated_evidence["Tests"]
            ):
                errors.append(
                    f"{label}: active Tests evidence does not consume fixture {fixture.path.relative_to(root)} at an exact linked Tests locator"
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
    seen_manifest_ids: dict[str, Path] = {}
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
        manifest, manifest_parse_errors = source_manifest_entries(path, text)
        errors.extend(manifest_parse_errors)
        if not manifest:
            errors.append(f"{path}: source manifest must contain at least one entry")
        manifest_locators: dict[str, str] = {}
        for entry in manifest:
            previous_id = seen_manifest_ids.get(entry.identifier)
            if previous_id is not None:
                errors.append(
                    f"{path}: duplicate source-manifest ID {entry.identifier!r}; first defined in {previous_id}"
                )
            else:
                seen_manifest_ids[entry.identifier] = path
            errors.extend(validate_manifest_entry(entry, rfc))
            locator = entry.fields.get("Locator")
            if locator:
                normalized = normalized_official_locator(locator)
                previous = manifest_locators.get(normalized)
                if previous is not None:
                    errors.append(
                        f"{path}: {entry.identifier}: duplicate normalized manifest Locator {normalized!r}; first defined by {previous}"
                    )
                else:
                    manifest_locators[normalized] = entry.identifier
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
        manifest_assessments = [
            strip_code(entry.fields.get("Assessment", "")).lower()
            for entry in manifest
        ]
        manifest_dispositions = [
            strip_code(entry.fields.get("Disposition", "")).lower()
            for entry in manifest
        ]
        if inventory == "not-assessed":
            if metadata.get("Source manifest") != "non-exhaustive":
                errors.append(
                    f"{path}: not-assessed inventory requires Source manifest: non-exhaustive"
                )
            if any(value != "unassessed" for value in manifest_assessments):
                errors.append(
                    f"{path}: not-assessed inventory requires every manifest Assessment to be unassessed"
                )
        elif inventory == "candidate":
            if manifest and "candidate" not in manifest_assessments:
                errors.append(
                    f"{path}: candidate inventory requires at least one candidate manifest Assessment"
                )
        elif inventory == "reviewed":
            if any(value != "reviewed" for value in manifest_assessments):
                errors.append(
                    f"{path}: reviewed inventory requires every manifest entry to be reviewed"
                )
            if any(value == "pending" for value in manifest_dispositions):
                errors.append(
                    f"{path}: reviewed inventory requires terminal manifest dispositions"
                )
            if metadata.get("Independent review") != "complete":
                errors.append(
                    f"{path}: reviewed normative inventory requires Independent review: complete"
                )

        for entry, assessment, disposition in zip(
            manifest, manifest_assessments, manifest_dispositions
        ):
            if assessment in {"unassessed", "candidate"} and disposition != "pending":
                errors.append(
                    f"{path}: {entry.identifier}: {assessment} Assessment requires Disposition pending"
                )
            if assessment == "reviewed" and disposition == "pending":
                errors.append(
                    f"{path}: {entry.identifier}: reviewed Assessment requires a terminal Disposition"
                )

        if inventory in {"not-assessed", "candidate"}:
            for field in ("Reviewer", "Reviewed at"):
                if metadata.get(field) != "unavailable":
                    errors.append(
                        f"{path}: {inventory} inventory requires {field}: unavailable before review"
                    )
            algorithm = metadata.get("Digest algorithm")
            digest = metadata.get("Content digest")
            if (algorithm, digest) != ("unavailable", "unavailable"):
                if algorithm != "sha256":
                    errors.append(
                        f"{path}: pre-review candidate digest must use Digest algorithm sha256 or unavailable"
                    )
                if digest is None or re.fullmatch(r"[0-9a-f]{64}", digest) is None:
                    errors.append(
                        f"{path}: pre-review Content digest must be 64 lowercase hexadecimal characters or unavailable"
                    )
                elif algorithm == "sha256":
                    expected_digest = content_digest_for_text(path, text, rfc)
                    if digest != expected_digest:
                        errors.append(
                            f"{path}: Content digest does not match canonical v1 semantic content; recalculate after every manifest, card, relationship, or evidence change"
                        )
        if inventory in {"reviewed", "complete"}:
            review_requirements = {
                "Reviewer": metadata.get("Reviewer", ""),
                "Reviewed at": metadata.get("Reviewed at", ""),
                "Digest algorithm": metadata.get("Digest algorithm", ""),
                "Content digest": metadata.get("Content digest", ""),
            }
            for field, value in review_requirements.items():
                if value.strip().lower() in PLACEHOLDER_REVIEW_VALUES:
                    errors.append(
                        f"{path}: {inventory} normative inventory requires {field} with a non-placeholder value"
                    )
            reviewer = metadata.get("Reviewer", "").strip()
            if (
                reviewer.lower() not in PLACEHOLDER_REVIEW_VALUES
                and len(reviewer) < 3
            ):
                errors.append(f"{path}: Reviewer must identify a real reviewer")
            reviewed_at = metadata.get("Reviewed at", "").strip()
            if reviewed_at.lower() not in PLACEHOLDER_REVIEW_VALUES:
                try:
                    if re.fullmatch(
                        r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z", reviewed_at
                    ) is None:
                        raise ValueError
                    datetime.strptime(reviewed_at, "%Y-%m-%dT%H:%M:%SZ")
                except ValueError:
                    errors.append(
                        f"{path}: Reviewed at must be a strict UTC RFC3339 timestamp like 2026-07-16T12:00:00Z"
                    )
            algorithm = metadata.get("Digest algorithm", "").strip()
            if (
                algorithm.lower() not in PLACEHOLDER_REVIEW_VALUES
                and algorithm != "sha256"
            ):
                errors.append(f"{path}: Digest algorithm must be 'sha256'")
            digest = metadata.get("Content digest", "").strip()
            if (
                digest.lower() not in PLACEHOLDER_REVIEW_VALUES
                and re.fullmatch(r"[0-9a-f]{64}", digest) is None
            ):
                errors.append(
                    f"{path}: Content digest must be 64 lowercase hexadecimal characters"
                )
            elif (
                algorithm == "sha256"
                and re.fullmatch(r"[0-9a-f]{64}", digest) is not None
            ):
                expected_digest = content_digest_for_text(path, text, rfc)
                if digest != expected_digest:
                    errors.append(
                        f"{path}: Content digest does not match canonical v1 semantic content; recalculate after every manifest, card, relationship, or evidence change"
                    )
        if inventory in {"not-assessed", "candidate", "reviewed"}:
            if requirement_count is not None and requirement_count != "unavailable":
                errors.append(
                    f"{path}: requirement count must be 'unavailable' until the normative inventory is complete"
                )
            if percentage is not None and percentage != "unavailable":
                errors.append(
                    f"{path}: coverage percentage must be 'unavailable' until the normative inventory is complete"
                )
        elif inventory == "complete":
            if metadata.get("Source manifest") != "exhaustive":
                errors.append(
                    f"{path}: complete normative inventory requires Source manifest: exhaustive"
                )
            non_reviewed_manifest = [
                entry.identifier
                for entry in manifest
                if strip_code(entry.fields.get("Assessment", "")).lower() != "reviewed"
            ]
            if non_reviewed_manifest:
                errors.append(
                    f"{path}: complete normative inventory requires every manifest entry to be reviewed: {', '.join(non_reviewed_manifest)}"
                )
            pending_manifest = [
                entry.identifier
                for entry in manifest
                if strip_code(entry.fields.get("Disposition", "")).lower() == "pending"
            ]
            if pending_manifest:
                errors.append(
                    f"{path}: complete normative inventory requires terminal manifest dispositions: {', '.join(pending_manifest)}"
                )
            if not cards:
                errors.append(f"{path}: a complete normative inventory must contain requirement cards")
            inventory_locators = {
                normalized_official_locator(entry.fields["Locator"])
                for entry in manifest
                if strip_code(entry.fields.get("Disposition", "")).lower() == "inventory"
                and entry.fields.get("Locator")
            }
            card_locators = {
                normalized_official_locator(card.fields["Source"])
                for card in cards
                if card.fields.get("Source")
            }
            missing_from_manifest = sorted(card_locators - inventory_locators)
            if missing_from_manifest:
                errors.append(
                    f"{path}: complete normative inventory has requirement-card Sources not dispositioned as inventory: {', '.join(missing_from_manifest)}"
                )
            missing_cards = sorted(inventory_locators - card_locators)
            if missing_cards:
                errors.append(
                    f"{path}: complete normative inventory has manifest inventory locators without requirement cards: {', '.join(missing_cards)}"
                )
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
