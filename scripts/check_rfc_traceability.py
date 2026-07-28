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
import subprocess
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
    "Audited implementation commit",
    "Overall coverage",
    "Requirement count",
    "Coverage percentage",
)
METADATA_RE = re.compile(r"^- ([A-Za-z ]+):\s*(.+?)\s*$", re.MULTILINE)
CARD_ID_RE = re.compile(
    r"rfc(?P<rfc>\d{4})-(?:\d+(?:\.\d+)*|appendix-[a-z0-9.]+)-\d{3}"
)
MANIFEST_ID_RE = re.compile(r"source-rfc(?P<rfc>\d{4})-\d{3}")
ATX_HEADING_RE = re.compile(
    r"^ {0,3}(?P<marks>#{2,3})(?:[ \t]+|$)"
    r"(?P<title>.*?)(?:[ \t]+#+[ \t]*)?$"
)
FIELD_RE = re.compile(
    r"^ {0,3}- (?P<key>[A-Za-z][A-Za-z -]*):[ \t]*(?P<value>.*)$"
)
FIELD_CONTINUATION_RE = re.compile(r"^(?: {2,}|\t+)(?P<value>.*)$")
NUMERIC_PERCENT_RE = re.compile(r"(?<![\w.])[-+]?(?:\d+(?:\.\d+)?|\.\d+)\s*%")
ENCODED_URL_DELIMITER_RE = re.compile(
    r"%(?:2[fF]|3[aA]|3[fF]|23|5[bB]|5[dD]|40)"
)

AUDIT_VALUES = {
    "Source manifest": {"non-exhaustive", "exhaustive"},
    "Normative inventory": {"not-assessed", "candidate", "reviewed", "complete"},
    "Errata review": {"not-started", "in-progress", "complete"},
    "Implementation audit": {"not-started", "initial", "in-progress", "complete"},
    "Independent review": {"not-started", "in-progress", "complete"},
    "Overall coverage": {"not-assessed", "partial", "missing", "complete"},
}
MANIFEST_FIELDS = (
    "Kind",
    "Locator",
    "Assessment",
    "Disposition",
    "Upstream status",
    "Local treatment",
    "Notes",
)
MANIFEST_KINDS = {
    "document",
    "front-matter",
    "section",
    "appendix",
    "back-matter",
    "erratum",
    "normative-reference",
    "informative-reference",
    "update",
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
UPSTREAM_STATUSES = {
    "unassessed",
    "base-rfc",
    "verified",
    "held-for-document-update",
    "reported",
    "rejected",
    "incorporated-normative",
    "cited-informative",
    "standards-track-update",
}
LOCAL_TREATMENTS = {
    "pending",
    "base",
    "document-update-compatibility",
    "reported-hypothesis",
    "rejected-non-change",
    "boundary",
}
UPSTREAM_LOCAL_TREATMENTS = {
    "base-rfc": "base",
    "verified": "base",
    "held-for-document-update": "document-update-compatibility",
    "reported": "reported-hypothesis",
    "rejected": "rejected-non-change",
    "incorporated-normative": "boundary",
    "cited-informative": "boundary",
    "standards-track-update": "boundary",
}
KIND_UPSTREAM_STATUSES = {
    "document": frozenset({"base-rfc"}),
    "front-matter": frozenset({"base-rfc"}),
    "section": frozenset({"base-rfc"}),
    "appendix": frozenset({"base-rfc"}),
    "back-matter": frozenset({"base-rfc"}),
    "erratum": frozenset(
        {
            "verified",
            "held-for-document-update",
            "reported",
            "rejected",
        }
    ),
    "normative-reference": frozenset({"incorporated-normative"}),
    "informative-reference": frozenset({"cited-informative"}),
    "update": frozenset({"standards-track-update"}),
}
CARD_FIELDS = (
    "Source",
    "Original keyword",
    "Canonical level",
    "Actor",
    "Applies when",
    "Requirement categories",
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
REQUIREMENT_CATEGORIES = {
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

# RFC Editor errata snapshot cross-checked on 2026-07-16. Refresh this catalog
# from the official per-RFC errata pages whenever the checked-in review is
# resumed or completed.
RFC_ERRATA = {
    7642: frozenset({7696, 8326, 8470}),
    7643: frozenset(
        {
            4979,
            5368,
            5606,
            5607,
            5990,
            5991,
            5999,
            6000,
            6001,
            6004,
            6005,
            6007,
            6011,
            6403,
            6438,
            6727,
            7522,
            7921,
            8011,
            8279,
            8280,
            8281,
            8358,
            8359,
            8360,
            8361,
            8362,
            8363,
            8366,
            8415,
            8417,
            8418,
            8419,
            8435,
            8450,
            8471,
            8472,
            8475,
            8924,
            9018,
        }
    ),
    7644: frozenset(
        {
            4670,
            4690,
            4978,
            5050,
            5295,
            6010,
            6893,
            7122,
            7319,
            7322,
            7898,
            7916,
            8057,
            8084,
            8096,
            8097,
            8365,
            8367,
        }
    ),
    9865: frozenset(),
    9944: frozenset(),
    9967: frozenset(),
}

INVENTORY_CONTRACT_RFCS = (7643, 7644)
INVENTORY_CONTRACT_SCHEMA = "scimera-rfc-inventory-contract-v2"
COMPLETION_DENOMINATOR_SCHEMA = "scimera-rfc-completion-denominator-v1"
CLOSURE_REQUEST_SCHEMA = "scimera-rfc-closure-request-v3"
CLOSURE_RECEIPT_SCHEMA = "scimera-rfc-closure-receipt-v3"
INVENTORY_DIGEST_PREFIX = b"scimera-rfc-inventory-contract-v2\n"
CANDIDATE_PAYLOAD_DIGEST_PREFIX = b"scimera-rfc-candidate-payload-v1\n"
CLOSURE_DIGEST_PREFIX = b"scimera-rfc-closure-request-v3\n"
CANDIDATE_PAYLOAD_FIELDS = (
    "source_parts",
    "normative_references",
    "updates",
    "errata",
    "candidate_requirements",
)
# Independently reviewed trust anchors for the exact issue 49/50 extraction.
# Never regenerate these from the working contract during validation.
EXPECTED_CANDIDATE_PAYLOAD_DIGESTS = {
    7643: "522ac3801f3ef678f6d826db3123c36033cf119479fc57954c429211e91c81e7",
    7644: "a3401115421bcdaf8364635496af197e9eb64ea4316da1a62432cfec64a44885",
}
CLOSURE_COVERED_PATHS = tuple(
    path
    for rfc in INVENTORY_CONTRACT_RFCS
    for path in (
        f"docs/rfcs/contracts/rfc{rfc}.json",
        f"docs/rfcs/rfc{rfc}.md",
    )
) + ("scripts/check_rfc_traceability.py",)
COMPLETION_SEMANTIC_FIELDS = (
    "Source",
    "Original keyword",
    "Canonical level",
    "Actor",
    "Applies when",
    "Requirement categories",
    "Owner",
    "Enforcement",
    "Summary",
    "Cross-RFC relationships",
)
EXPECTED_BASELINE_ANCHORS = {
    7643: {
        "issue": "https://github.com/salasebas/scimera/issues/49",
        "commit": "800b5dcbe8323f4b429a526c52c1079817ed82b8",
        "path": "plans/rfc7643/08-wayfinder-normative-baseline.md",
        "blob_sha": "11fde84b45db0f7fab844bd12ac4aecbd1535f1f",
        "sha256": "bcdf1f6c7069af81d06fc006afed6106ff5e618cab64523fc42f5f05b92ee873",
        "audit_date": "2026-07-26",
        "official_text_sha256": "df799c112a3fa5be3c0fe054c08b1f4eb5d07590c4c8343a014c4537bf638ae3",
    },
    7644: {
        "issue": "https://github.com/salasebas/scimera/issues/50",
        "commit": "bc1d61bbe41abf6e4afc323f47938250e6f84cae",
        "path": "plans/rfc7644/wayfinder-normative-baseline.md",
        "blob_sha": "c43359cc03f129e2d6b979d26cfa0d5e3ddfe0d3",
        "sha256": "4ce24e04a749d12cc56b1db17205358a1009794ff381da00f0434b07d6e5009a",
        "audit_date": "2026-07-26",
        "official_text_sha256": "b9078e016c98b86934a23c80926b74fc8b59885ab2943729ec2493c17488a09b",
    },
}
EXPECTED_CONTRACT_COUNTS = {
    7643: {
        "source_parts": 57,
        "normative_references": 18,
        "updates": 4,
        "candidate_requirements": 122,
    },
    7644: {
        "source_parts": 64,
        "normative_references": 17,
        "updates": 2,
        "candidate_requirements": 294,
    },
}
REQUIRED_REVIEW_KINDS = {
    "affected-rfc",
    "code-security-api",
    "standards-spec",
    "final-normative",
}
COMMON_REVIEW_FIELDS = {
    "kind",
    "reviewer_id",
    "reviewed_at",
    "implementation_commit",
    "canonical_digest",
    "verdict",
}


class DuplicateJsonKeyError(ValueError):
    pass


def _object_without_duplicate_keys(
    pairs: list[tuple[str, object]],
) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise DuplicateJsonKeyError(f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def strict_json_loads(text: str) -> object:
    """Parse JSON while rejecting duplicate object keys at every depth."""

    return json.loads(text, object_pairs_hook=_object_without_duplicate_keys)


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


@dataclass(frozen=True)
class MarkdownHeading:
    level: int
    title: str
    start: int
    end: int
    parent_h2: str | None


@dataclass(frozen=True)
class RustToken:
    kind: str
    value: str
    line: int


@dataclass(frozen=True)
class InventoryContract:
    path: Path
    rfc: int
    data: dict[str, object]

    @property
    def stage(self) -> str:
        return str(self.data.get("stage", ""))

    @property
    def source_contracts(self) -> dict[str, dict[str, str]]:
        contracts: dict[str, dict[str, str]] = {}
        for row in self.data.get("record_sources", []):
            identifier, kind, locator, upstream_status, local_treatment = row
            contracts[str(identifier)] = {
                "Kind": str(kind),
                "Locator": str(locator),
                "Upstream status": str(upstream_status),
                "Local treatment": str(local_treatment),
            }
        return contracts

    @property
    def present_card_contracts(self) -> dict[str, dict[str, object]]:
        contracts: dict[str, dict[str, object]] = {}
        for row in self.data.get("present_cards", []):
            identifier, source, keyword, level, categories, *rest = row
            contract: dict[str, object] = {
                "Source": str(source),
                "Original keyword": str(keyword),
                "Canonical level": str(level),
                "Requirement categories": frozenset(
                    str(category) for category in categories
                ),
            }
            if rest:
                contract["Cross-RFC relationships"] = str(rest[0])
            contracts[str(identifier)] = contract
        return contracts

    @property
    def candidate_requirement_ids(self) -> frozenset[str]:
        return frozenset(
            str(row[0]) for row in self.data.get("candidate_requirements", [])
        )

    @property
    def candidate_requirement_sources(self) -> dict[str, str]:
        return {
            str(row[0]): str(row[1])
            for row in self.data.get("candidate_requirements", [])
        }

    @property
    def completion_rows(self) -> list[dict[str, object]]:
        denominator = self.data.get("completion_denominator")
        if not isinstance(denominator, dict):
            return []
        rows = denominator.get("rows")
        if not isinstance(rows, list):
            return []
        return [row for row in rows if isinstance(row, dict)]

    @property
    def completion_requirement_ids(self) -> frozenset[str]:
        return frozenset(str(row.get("id", "")) for row in self.completion_rows)

    @property
    def completion_card_contracts(self) -> dict[str, dict[str, str]]:
        contracts: dict[str, dict[str, str]] = {}
        for row in self.completion_rows:
            identifier = str(row.get("id", ""))
            fields = row.get("fields")
            if isinstance(fields, dict):
                contracts[identifier] = {
                    field: str(fields.get(field, ""))
                    for field in COMPLETION_SEMANTIC_FIELDS
                }
        return contracts


def strip_code(value: str) -> str:
    value = value.strip()
    if len(value) >= 2 and value.startswith("`") and value.endswith("`"):
        return value[1:-1].strip()
    return value


def _mask_range(chars: list[str], start: int, end: int) -> None:
    for index in range(start, end):
        if chars[index] not in "\r\n":
            chars[index] = " "


def live_markdown_text(text: str) -> str:
    """Mask HTML comments and fenced code while preserving source positions."""

    chars = list(text)
    cursor = 0
    while True:
        start = text.find("<!--", cursor)
        if start < 0:
            break
        close = text.find("-->", start + 4)
        end = len(text) if close < 0 else close + 3
        _mask_range(chars, start, end)
        cursor = end

    comment_masked = "".join(chars)
    offset = 0
    fence_char: str | None = None
    fence_length = 0
    for line in comment_masked.splitlines(keepends=True):
        content = line.rstrip("\r\n")
        if fence_char is None:
            opener = re.match(
                r"^ {0,3}(?P<fence>`{3,}|~{3,})(?P<info>.*)$", content
            )
            if opener is not None:
                fence = opener.group("fence")
                if fence[0] != "`" or "`" not in opener.group("info"):
                    fence_char = fence[0]
                    fence_length = len(fence)
                    _mask_range(chars, offset, offset + len(line))
        else:
            _mask_range(chars, offset, offset + len(line))
            if re.fullmatch(
                rf" {{0,3}}{re.escape(fence_char)}{{{fence_length},}}[ \t]*",
                content,
            ):
                fence_char = None
                fence_length = 0
        offset += len(line)
    return "".join(chars)


def markdown_headings(text: str) -> tuple[str, list[MarkdownHeading]]:
    live = live_markdown_text(text)
    headings: list[MarkdownHeading] = []
    parent_h2: str | None = None
    offset = 0
    for line in live.splitlines(keepends=True):
        content = line.rstrip("\r\n")
        match = ATX_HEADING_RE.fullmatch(content)
        if match is not None:
            level = len(match.group("marks"))
            title = match.group("title").strip()
            if level == 2:
                parent_h2 = title
            headings.append(
                MarkdownHeading(
                    level=level,
                    title=title,
                    start=offset,
                    end=offset + len(line),
                    parent_h2=parent_h2 if level == 3 else None,
                )
            )
        offset += len(line)
    return live, headings


def parsed_fields(
    path: Path,
    title: str,
    body: str,
    allowed_fields: tuple[str, ...],
) -> tuple[dict[str, str], list[str]]:
    parsed: list[tuple[str, str]] = []
    lines = body.splitlines()
    index = 0
    while index < len(lines):
        match = FIELD_RE.fullmatch(lines[index])
        if match is None:
            index += 1
            continue
        key = match.group("key")
        values = [match.group("value").strip()]
        index += 1
        while index < len(lines):
            continuation_index = index
            blank_lines = 0
            while (
                continuation_index < len(lines)
                and not lines[continuation_index].strip()
            ):
                blank_lines += 1
                continuation_index += 1
            if continuation_index >= len(lines):
                break
            continuation = FIELD_CONTINUATION_RE.fullmatch(
                lines[continuation_index]
            )
            if continuation is None or not lines[continuation_index].strip():
                break
            values.extend("" for _ in range(blank_lines))
            values.append(continuation.group("value").strip())
            index = continuation_index + 1
        parsed.append((key, "\n".join(values).strip()))

    errors: list[str] = []
    counts = Counter(key for key, _ in parsed)
    for field, count in sorted(counts.items()):
        if count > 1:
            errors.append(f"{path}: {title}: duplicate field {field!r}")
        if field not in allowed_fields:
            errors.append(f"{path}: {title}: unknown field {field!r}")
    return {key: value for key, value in parsed}, errors


def metadata_entries(text: str) -> list[tuple[str, str]]:
    live, headings = markdown_headings(text)
    first_h2 = next(
        (heading.start for heading in headings if heading.level == 2), len(live)
    )
    header = live[:first_h2]
    return [(key, strip_code(value)) for key, value in METADATA_RE.findall(header)]


def metadata_for(text: str) -> dict[str, str]:
    return dict(metadata_entries(text))


def requirement_cards(path: Path, text: str) -> tuple[list[RequirementCard], list[str]]:
    live, headings = markdown_headings(text)
    cards: list[RequirementCard] = []
    errors: list[str] = []
    for index, heading in enumerate(headings):
        if heading.level != 3:
            continue
        title = heading.title
        if not title.lower().startswith("rfc"):
            continue
        if heading.parent_h2 != "Normative requirement inventory":
            errors.append(
                f"{path}: requirement-card heading {title!r} must be under "
                "'## Normative requirement inventory'"
            )
            continue
        match = CARD_ID_RE.fullmatch(title)
        if match is None:
            errors.append(f"{path}: malformed requirement-card heading {title!r}")
            continue

        end = headings[index + 1].start if index + 1 < len(headings) else len(live)
        fields, field_errors = parsed_fields(
            path, title, live[heading.end : end], CARD_FIELDS
        )
        errors.extend(field_errors)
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
    live, headings = markdown_headings(text)
    entries_out: list[SourceManifestEntry] = []
    errors: list[str] = []
    for index, heading in enumerate(headings):
        if heading.level != 3:
            continue
        title = heading.title
        if not title.lower().startswith("source-"):
            continue
        if heading.parent_h2 != "Source manifest":
            errors.append(
                f"{path}: source-manifest heading {title!r} must be under "
                "'## Source manifest'"
            )
            continue
        match = MANIFEST_ID_RE.fullmatch(title)
        if match is None:
            errors.append(f"{path}: malformed source-manifest heading {title!r}")
            continue
        end = headings[index + 1].start if index + 1 < len(headings) else len(live)
        fields, field_errors = parsed_fields(
            path, title, live[heading.end : end], MANIFEST_FIELDS
        )
        errors.extend(field_errors)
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


def canonical_json_digest(prefix: bytes, payload: dict[str, object]) -> str:
    serialized = json.dumps(
        payload, ensure_ascii=False, separators=(",", ":"), sort_keys=True
    ).encode("utf-8")
    return hashlib.sha256(prefix + serialized).hexdigest()


def inventory_contract_digest(contract: InventoryContract) -> str:
    return canonical_json_digest(INVENTORY_DIGEST_PREFIX, contract.data)


def candidate_payload_digest(data: dict[str, object], rfc: int) -> str:
    """Digest only the prerequisite-derived, immutable candidate payload."""

    payload = {
        "rfc": rfc,
        **{field: data.get(field) for field in CANDIDATE_PAYLOAD_FIELDS},
    }
    return canonical_json_digest(CANDIDATE_PAYLOAD_DIGEST_PREFIX, payload)


def _contract_rows(
    data: dict[str, object],
    field: str,
    path: Path,
    errors: list[str],
) -> list[object]:
    value = data.get(field)
    if not isinstance(value, list):
        errors.append(f"{path}: contract field {field!r} must be a JSON array")
        return []
    return value


def _valid_contract_row(
    row: object,
    lengths: set[int],
    label: str,
    errors: list[str],
) -> list[object] | None:
    if not isinstance(row, list) or len(row) not in lengths:
        errors.append(
            f"{label}: expected a JSON array with length in {sorted(lengths)}"
        )
        return None
    if any(not isinstance(value, (str, int, list)) for value in row):
        errors.append(f"{label}: contains an unsupported JSON value")
        return None
    return row


def validate_completion_denominator(
    path: Path,
    rfc: int,
    stage: object,
    denominator: object,
    candidate_ids: set[str],
) -> list[str]:
    """Validate the separate, human-authored completion denominator."""

    errors: list[str] = []
    if stage == "candidate":
        if denominator is not None:
            errors.append(
                f"{path}: candidate contract must keep completion_denominator null; "
                "automation cannot fabricate the human-reviewed denominator"
            )
        return errors
    if stage != "reviewed":
        return errors
    if not isinstance(denominator, dict):
        return [
            f"{path}: reviewed contract requires a human-authored "
            "completion_denominator object"
        ]

    required_fields = {
        "schema",
        "candidate_payload_digest",
        "rows",
        "excluded_candidate_rows",
    }
    if set(denominator) != required_fields:
        errors.append(
            f"{path}: completion_denominator fields must be exactly "
            f"{', '.join(sorted(required_fields))}"
        )
    if denominator.get("schema") != COMPLETION_DENOMINATOR_SCHEMA:
        errors.append(
            f"{path}: completion_denominator schema must be "
            f"{COMPLETION_DENOMINATOR_SCHEMA!r}"
        )
    if denominator.get("candidate_payload_digest") != (
        EXPECTED_CANDIDATE_PAYLOAD_DIGESTS[rfc]
    ):
        errors.append(
            f"{path}: completion_denominator must reference the exact pinned "
            "candidate payload digest"
        )

    rows = denominator.get("rows")
    if not isinstance(rows, list):
        errors.append(f"{path}: completion_denominator rows must be a JSON array")
        rows = []
    final_ids: set[str] = set()
    mapped_candidate_ids: set[str] = set()
    for index, row in enumerate(rows):
        label = f"{path}: completion_denominator rows[{index}]"
        if not isinstance(row, dict):
            errors.append(f"{label} must be a JSON object")
            continue
        if set(row) != {"id", "candidate_ids", "fields", "review_rationale"}:
            errors.append(
                f"{label} fields must be exactly 'candidate_ids', 'fields', "
                "'id', and 'review_rationale'"
            )
        identifier = row.get("id")
        if (
            not isinstance(identifier, str)
            or CARD_ID_RE.fullmatch(identifier) is None
            or not identifier.startswith(f"rfc{rfc}-")
        ):
            errors.append(f"{label} has malformed final requirement ID {identifier!r}")
        elif identifier in final_ids:
            errors.append(f"{label} duplicates final requirement ID {identifier!r}")
        else:
            final_ids.add(identifier)

        rationale = row.get("review_rationale")
        if not isinstance(rationale, str) or not rationale.strip():
            errors.append(f"{label} review_rationale must be non-empty")

        row_candidate_ids = row.get("candidate_ids")
        if not isinstance(row_candidate_ids, list):
            errors.append(f"{label} candidate_ids must be a JSON array")
        else:
            seen_in_row: set[str] = set()
            for candidate_index, candidate_id in enumerate(row_candidate_ids):
                candidate_label = f"{label} candidate_ids[{candidate_index}]"
                if not isinstance(candidate_id, str):
                    errors.append(f"{candidate_label} must be a string")
                elif candidate_id not in candidate_ids:
                    errors.append(
                        f"{candidate_label} is not in the pinned candidate payload: "
                        f"{candidate_id!r}"
                    )
                elif candidate_id in seen_in_row:
                    errors.append(
                        f"{candidate_label} duplicates {candidate_id!r} in this row"
                    )
                else:
                    seen_in_row.add(candidate_id)
                    mapped_candidate_ids.add(candidate_id)

        fields = row.get("fields")
        if not isinstance(fields, dict):
            errors.append(f"{label} fields must be a JSON object")
        else:
            if set(fields) != set(COMPLETION_SEMANTIC_FIELDS):
                errors.append(
                    f"{label} semantic fields must be exactly "
                    f"{', '.join(COMPLETION_SEMANTIC_FIELDS)}"
                )
            for field in COMPLETION_SEMANTIC_FIELDS:
                value = fields.get(field)
                if not isinstance(value, str) or not value.strip():
                    errors.append(f"{label} semantic field {field!r} must be non-empty")

    exclusions = denominator.get("excluded_candidate_rows")
    if not isinstance(exclusions, list):
        errors.append(
            f"{path}: completion_denominator excluded_candidate_rows must be a JSON array"
        )
        exclusions = []
    excluded_candidate_ids: set[str] = set()
    for index, exclusion in enumerate(exclusions):
        label = f"{path}: completion_denominator excluded_candidate_rows[{index}]"
        if not isinstance(exclusion, dict):
            errors.append(f"{label} must be a JSON object")
            continue
        if set(exclusion) != {"candidate_id", "review_rationale"}:
            errors.append(
                f"{label} fields must be exactly 'candidate_id' and "
                "'review_rationale'"
            )
        candidate_id = exclusion.get("candidate_id")
        if not isinstance(candidate_id, str) or candidate_id not in candidate_ids:
            errors.append(
                f"{label} candidate_id is not in the pinned candidate payload: "
                f"{candidate_id!r}"
            )
        elif candidate_id in excluded_candidate_ids:
            errors.append(f"{label} duplicates excluded candidate ID {candidate_id!r}")
        else:
            excluded_candidate_ids.add(candidate_id)
        rationale = exclusion.get("review_rationale")
        if not isinstance(rationale, str) or not rationale.strip():
            errors.append(f"{label} review_rationale must be non-empty")

    overlap = sorted(mapped_candidate_ids & excluded_candidate_ids)
    if overlap:
        errors.append(
            f"{path}: completion_denominator maps and excludes the same candidate "
            f"IDs: {', '.join(overlap)}"
        )
    unreconciled = sorted(
        candidate_ids - mapped_candidate_ids - excluded_candidate_ids
    )
    if unreconciled:
        errors.append(
            f"{path}: completion_denominator leaves candidate rows unreconciled: "
            f"{', '.join(unreconciled)}"
        )
    return errors


def validate_inventory_contract(
    path: Path, rfc: int, data: dict[str, object]
) -> list[str]:
    errors: list[str] = []
    required_fields = {
        "schema",
        "rfc",
        "stage",
        "baseline",
        "human_gates",
        "source_parts",
        "normative_references",
        "updates",
        "errata",
        "record_sources",
        "present_cards",
        "candidate_requirements",
        "completion_denominator",
    }
    missing_fields = sorted(required_fields - set(data))
    extra_fields = sorted(set(data) - required_fields)
    if missing_fields:
        errors.append(f"{path}: missing contract fields: {', '.join(missing_fields)}")
    if extra_fields:
        errors.append(f"{path}: unknown contract fields: {', '.join(extra_fields)}")
    if data.get("schema") != INVENTORY_CONTRACT_SCHEMA:
        errors.append(
            f"{path}: schema must be {INVENTORY_CONTRACT_SCHEMA!r}"
        )
    if data.get("rfc") != rfc:
        errors.append(f"{path}: rfc must be {rfc}")
    stage = data.get("stage")
    if not isinstance(stage, str):
        errors.append(f"{path}: stage must be a JSON string")
    elif stage not in {"candidate", "reviewed"}:
        errors.append(f"{path}: stage must be 'candidate' or 'reviewed'")

    baseline = data.get("baseline")
    if baseline != EXPECTED_BASELINE_ANCHORS[rfc]:
        errors.append(
            f"{path}: baseline provenance is stale or differs from the "
            f"closed prerequisite contract for RFC {rfc}"
        )
    if candidate_payload_digest(data, rfc) != EXPECTED_CANDIDATE_PAYLOAD_DIGESTS[rfc]:
        errors.append(
            f"{path}: candidate payload digest does not match the pinned "
            f"prerequisite extraction for RFC {rfc}"
        )
    if data.get("human_gates") != {
        "affected_rfc_review": "required",
        "final_normative_review": "required",
    }:
        errors.append(
            f"{path}: human_gates must keep affected-RFC and final normative "
            "review required; the checker cannot self-certify them"
        )

    expected_counts = EXPECTED_CONTRACT_COUNTS[rfc]
    source_rows = _contract_rows(data, "source_parts", path, errors)
    if len(source_rows) != expected_counts["source_parts"]:
        errors.append(
            f"{path}: source_parts must contain the frozen candidate "
            f"{expected_counts['source_parts']} "
            f"parts, found {len(source_rows)}"
        )
    source_ids: set[str] = set()
    section_locators: set[str] = set()
    part_kinds: list[str] = []
    document = f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    for index, raw_row in enumerate(source_rows):
        label = f"{path}: source_parts[{index}]"
        row = _valid_contract_row(raw_row, {3, 4}, label, errors)
        if row is None:
            continue
        identifier, kind, locator = (str(row[0]), str(row[1]), str(row[2]))
        if identifier in source_ids:
            errors.append(f"{label}: duplicate source-part ID {identifier!r}")
        source_ids.add(identifier)
        part_kinds.append(kind)
        if kind == "section":
            match = re.fullmatch(
                rf"part-rfc{rfc}-section-([A-Za-z0-9.]+)", identifier
            )
            if match is None:
                errors.append(f"{label}: malformed section source-part ID")
            else:
                expected_locator = f"{document}#section-{match.group(1)}"
                if locator != expected_locator:
                    errors.append(
                        f"{label}: locator must be {expected_locator!r}, found {locator!r}"
                    )
            if locator in section_locators:
                errors.append(f"{label}: duplicate section locator {locator!r}")
            section_locators.add(locator)
        elif kind in {"front-matter", "back-matter"}:
            if identifier != f"part-rfc{rfc}-{kind}":
                errors.append(f"{label}: malformed grouped source-part ID")
            if locator != document:
                errors.append(
                    f"{label}: grouped {kind} locator must be {document!r}"
                )
        else:
            errors.append(f"{label}: invalid source-part kind {kind!r}")
    for kind in ("front-matter", "back-matter"):
        if part_kinds.count(kind) != 1:
            errors.append(f"{path}: source_parts must contain exactly one {kind}")

    reference_rows = _contract_rows(data, "normative_references", path, errors)
    if len(reference_rows) != expected_counts["normative_references"]:
        errors.append(
            f"{path}: normative_references must contain "
            f"{expected_counts['normative_references']} entries, found {len(reference_rows)}"
        )
    references = [str(value) for value in reference_rows]
    if len(references) != len(set(references)):
        errors.append(f"{path}: normative_references contains duplicates")
    for locator in references:
        if not (
            re.fullmatch(
                r"https://www\.rfc-editor\.org/rfc/rfc\d{4}\.html", locator
            )
            or locator == "https://www.w3.org/TR/xmlschema11-2/#dateTime"
        ):
            errors.append(
                f"{path}: normative reference is not an exact reviewed locator: {locator!r}"
            )

    update_rows = _contract_rows(data, "updates", path, errors)
    if len(update_rows) != expected_counts["updates"]:
        errors.append(
            f"{path}: updates must contain {expected_counts['updates']} entries, "
            f"found {len(update_rows)}"
        )
    update_locators: set[str] = set()
    for index, raw_row in enumerate(update_rows):
        label = f"{path}: updates[{index}]"
        row = _valid_contract_row(raw_row, {2}, label, errors)
        if row is None:
            continue
        locator, digest = str(row[0]), str(row[1])
        if locator in update_locators:
            errors.append(f"{label}: duplicate update locator {locator!r}")
        update_locators.add(locator)
        if re.fullmatch(r"[0-9a-f]{64}", digest) is None:
            errors.append(f"{label}: update text digest must be SHA-256")

    errata_rows = _contract_rows(data, "errata", path, errors)
    errata_ids: set[int] = set()
    for index, raw_row in enumerate(errata_rows):
        label = f"{path}: errata[{index}]"
        row = _valid_contract_row(raw_row, {3}, label, errors)
        if row is None or not isinstance(row[0], int):
            if row is not None:
                errors.append(f"{label}: EID must be an integer")
            continue
        eid, upstream_status, local_treatment = (
            row[0],
            str(row[1]),
            str(row[2]),
        )
        if eid in errata_ids:
            errors.append(f"{label}: duplicate EID {eid}")
        errata_ids.add(eid)
        expected_treatment = UPSTREAM_LOCAL_TREATMENTS.get(upstream_status)
        if upstream_status not in KIND_UPSTREAM_STATUSES["erratum"]:
            errors.append(f"{label}: invalid erratum upstream status {upstream_status!r}")
        elif local_treatment != expected_treatment:
            errors.append(
                f"{label}: {upstream_status!r} requires local treatment "
                f"{expected_treatment!r}"
            )
    missing_errata = sorted(RFC_ERRATA[rfc] - errata_ids)
    extra_errata = sorted(errata_ids - RFC_ERRATA[rfc])
    if missing_errata:
        errors.append(
            f"{path}: errata contract is missing cataloged RFC {rfc} EIDs: "
            + ", ".join(str(eid) for eid in missing_errata)
        )
    if extra_errata:
        errors.append(
            f"{path}: errata contract contains uncataloged RFC {rfc} EIDs: "
            + ", ".join(str(eid) for eid in extra_errata)
        )

    requirement_rows = _contract_rows(
        data, "candidate_requirements", path, errors
    )
    if len(requirement_rows) != expected_counts["candidate_requirements"]:
        errors.append(
            f"{path}: candidate_requirements must contain the baseline's "
            f"{expected_counts['candidate_requirements']} candidate rows, "
            f"found {len(requirement_rows)}"
        )
    requirement_ids: set[str] = set()
    for index, raw_row in enumerate(requirement_rows):
        label = f"{path}: candidate_requirements[{index}]"
        row = _valid_contract_row(raw_row, {6}, label, errors)
        if row is None:
            continue
        identifier, source = str(row[0]), str(row[1])
        match = CARD_ID_RE.fullmatch(identifier)
        if match is None or int(match.group("rfc")) != rfc:
            errors.append(f"{label}: malformed requirement ID {identifier!r}")
        if identifier in requirement_ids:
            errors.append(f"{label}: duplicate requirement ID {identifier!r}")
        requirement_ids.add(identifier)
        if source not in section_locators:
            errors.append(
                f"{label}: source {source!r} is absent from source_parts"
            )
        id_match = re.fullmatch(rf"rfc{rfc}-(.+)-\d{{3}}", identifier)
        if rfc == 7644 and id_match is not None and source != (
            f"{document}#section-{id_match.group(1)}"
        ):
            errors.append(
                f"{label}: ID section and exact source locator disagree"
            )
        for value_index, value in enumerate(row[2:], start=2):
            if not isinstance(value, str) or not value.strip():
                errors.append(
                    f"{label}: semantic column {value_index} must be non-empty"
                )

    source_contract_rows = _contract_rows(data, "record_sources", path, errors)
    source_contract_ids: set[str] = set()
    for index, raw_row in enumerate(source_contract_rows):
        label = f"{path}: record_sources[{index}]"
        row = _valid_contract_row(raw_row, {5}, label, errors)
        if row is None:
            continue
        identifier = str(row[0])
        if MANIFEST_ID_RE.fullmatch(identifier) is None:
            errors.append(f"{label}: malformed record source ID {identifier!r}")
        if identifier in source_contract_ids:
            errors.append(f"{label}: duplicate record source ID {identifier!r}")
        source_contract_ids.add(identifier)
        if any(not str(value).strip() for value in row[1:]):
            errors.append(f"{label}: record source fields must be non-empty")

    present_card_rows = _contract_rows(data, "present_cards", path, errors)
    present_card_ids: set[str] = set()
    for index, raw_row in enumerate(present_card_rows):
        label = f"{path}: present_cards[{index}]"
        row = _valid_contract_row(raw_row, {5, 6}, label, errors)
        if row is None:
            continue
        identifier = str(row[0])
        if identifier not in requirement_ids:
            errors.append(
                f"{label}: present card {identifier!r} is absent from "
                "candidate_requirements"
            )
        if identifier in present_card_ids:
            errors.append(f"{label}: duplicate present card ID {identifier!r}")
        present_card_ids.add(identifier)
        categories = row[4]
        if not isinstance(categories, list) or not categories:
            errors.append(f"{label}: categories must be a non-empty JSON array")
    errors.extend(
        validate_completion_denominator(
            path,
            rfc,
            data.get("stage"),
            data.get("completion_denominator"),
            requirement_ids,
        )
    )
    return errors


def load_inventory_contracts(
    root: Path,
) -> tuple[dict[int, InventoryContract], list[str]]:
    contract_dir = root / "docs" / "rfcs" / "contracts"
    errors: list[str] = []
    contracts: dict[int, InventoryContract] = {}
    expected_paths = {
        contract_dir / f"rfc{rfc}.json" for rfc in INVENTORY_CONTRACT_RFCS
    }
    actual_paths = (
        set(contract_dir.glob("rfc*.json")) if contract_dir.is_dir() else set()
    )
    for path in sorted(expected_paths - actual_paths):
        errors.append(f"missing RFC inventory contract: {path}")
    for path in sorted(actual_paths - expected_paths):
        errors.append(f"unexpected RFC inventory contract: {path}")
    for rfc in INVENTORY_CONTRACT_RFCS:
        path = contract_dir / f"rfc{rfc}.json"
        if not path.is_file():
            continue
        try:
            data = strict_json_loads(path.read_text(encoding="utf-8"))
        except (
            DuplicateJsonKeyError,
            json.JSONDecodeError,
            UnicodeDecodeError,
        ) as error:
            errors.append(f"{path}: invalid UTF-8 JSON: {error}")
            continue
        if not isinstance(data, dict):
            errors.append(f"{path}: contract root must be a JSON object")
            continue
        contract_errors = validate_inventory_contract(path, rfc, data)
        errors.extend(contract_errors)
        if not contract_errors:
            contracts[rfc] = InventoryContract(path=path, rfc=rfc, data=data)
    return contracts, errors


def _git_output(root: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", "-C", str(root), *args],
        capture_output=True,
        check=False,
        text=True,
    )


def _git_blob(
    root: Path, implementation_commit: str, path: str
) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        ["git", "-C", str(root), "show", f"{implementation_commit}:{path}"],
        capture_output=True,
        check=False,
    )


def validate_closure_git_state(
    root: Path, implementation_commit: str
) -> list[str]:
    """Require an existing exact HEAD and clean closure-covered blobs."""

    if re.fullmatch(r"[0-9a-f]{40}", implementation_commit) is None:
        return ["implementation commit must be a full lowercase Git SHA"]
    try:
        resolved = _git_output(
            root, "rev-parse", "--verify", f"{implementation_commit}^{{commit}}"
        )
    except OSError as error:
        return [f"cannot execute git to validate implementation commit: {error}"]
    if resolved.returncode != 0:
        return [
            f"implementation commit {implementation_commit} does not resolve to a commit"
        ]
    if resolved.stdout.strip() != implementation_commit:
        return [
            f"implementation commit {implementation_commit} does not resolve exactly"
        ]

    head = _git_output(root, "rev-parse", "HEAD")
    if head.returncode != 0:
        return [f"cannot resolve repository HEAD: {head.stderr.strip()}"]
    actual_head = head.stdout.strip()
    if actual_head != implementation_commit:
        return [
            f"implementation commit {implementation_commit} does not match "
            f"repository HEAD {actual_head}"
        ]

    changed_paths: list[str] = []
    for path in CLOSURE_COVERED_PATHS:
        blob = _git_blob(root, implementation_commit, path)
        if blob.returncode != 0:
            detail = blob.stderr.decode("utf-8", errors="replace").strip()
            return [
                f"cannot read closure-covered commit blob {path!r}: {detail}"
            ]
        try:
            working_content = (root / path).read_bytes()
        except OSError as error:
            return [f"cannot read closure-covered working path {path!r}: {error}"]
        if working_content != blob.stdout:
            changed_paths.append(path)
    if changed_paths:
        return [
            "closure-covered path differs from exact implementation commit blob: "
            + ", ".join(changed_paths)
        ]
    return []


def closure_request_for_repository(
    root: Path,
    implementation_commit: str,
    contracts: dict[int, InventoryContract] | None = None,
) -> dict[str, object]:
    """Bind the candidate RFC set and its canonical content to one commit."""

    git_errors = validate_closure_git_state(root, implementation_commit)
    if git_errors:
        raise ValueError("; ".join(git_errors))
    loaded_contracts, contract_errors = load_inventory_contracts(root)
    if contract_errors:
        raise ValueError("inventory contracts are invalid")
    if contracts is not None and any(
        rfc not in contracts
        or contracts[rfc].data != loaded_contracts[rfc].data
        for rfc in INVENTORY_CONTRACT_RFCS
    ):
        raise ValueError(
            "provided inventory contracts do not match clean HEAD working-tree blobs"
        )
    contracts = loaded_contracts
    inventories: list[dict[str, object]] = []
    record_stages: dict[int, str] = {}
    for rfc in INVENTORY_CONTRACT_RFCS:
        contract = contracts.get(rfc)
        if contract is None:
            raise ValueError(f"missing validated RFC {rfc} inventory contract")
        record_path = root / "docs" / "rfcs" / f"rfc{rfc}.md"
        record_text = record_path.read_text(encoding="utf-8")
        record_stage = metadata_for(record_text).get("Normative inventory", "")
        record_stages[rfc] = record_stage
        inventories.append(
            {
                "contract_stage": contract.stage,
                "contract_digest": inventory_contract_digest(contract),
                "record_inventory_stage": record_stage,
                "record_digest": content_digest_for_text(
                    record_path, record_text, rfc
                ),
                "rfc": rfc,
            }
        )
    request: dict[str, object] = {
        "affected_rfc_candidates": list(INVENTORY_CONTRACT_RFCS),
        "implementation_commit": implementation_commit,
        "inventories": inventories,
        "request_phase": (
            "closure"
            if not closure_eligibility_errors(root, contracts, record_stages)
            else "pre-closure"
        ),
        "required_reviews": sorted(REQUIRED_REVIEW_KINDS),
        "schema": CLOSURE_REQUEST_SCHEMA,
    }
    request["canonical_digest"] = canonical_json_digest(
        CLOSURE_DIGEST_PREFIX, request
    )
    return request


def validate_closure_request(
    root: Path,
    request: object,
    implementation_commit: str,
    contracts: dict[int, InventoryContract] | None = None,
) -> list[str]:
    """Verify externally retained human reviews for an exact closure request."""

    if not isinstance(request, dict):
        return ["closure request must be a JSON object"]
    try:
        expected = closure_request_for_repository(
            root, implementation_commit, contracts
        )
    except ValueError as error:
        return [f"closure request cannot be validated: {error}"]
    if request == expected:
        return []
    errors: list[str] = []
    if request.get("implementation_commit") != implementation_commit:
        errors.append(
            "closure request implementation_commit does not match the exact reviewed commit"
        )
    if request.get("canonical_digest") != expected["canonical_digest"]:
        errors.append(
            "closure request canonical_digest is stale for the exact commit, inventory contracts, or RFC records"
        )
    for field in (
        "schema",
        "affected_rfc_candidates",
        "inventories",
        "request_phase",
        "required_reviews",
    ):
        if request.get(field) != expected[field]:
            errors.append(f"closure request field {field!r} is stale or incomplete")
    return errors or ["closure request differs from canonical content"]


def closure_eligibility_errors(
    root: Path,
    contracts: dict[int, InventoryContract],
    record_stages: dict[int, str] | None = None,
) -> list[str]:
    """Report why an exact request remains pre-closure."""

    errors: list[str] = []
    for rfc in INVENTORY_CONTRACT_RFCS:
        contract = contracts.get(rfc)
        if contract is None:
            errors.append(f"RFC {rfc} inventory contract is missing")
            continue
        if contract.stage != "reviewed":
            errors.append(
                f"RFC {rfc} contract stage is {contract.stage!r}; closure "
                "requires a reviewed human completion denominator"
            )
        elif not contract.completion_rows:
            errors.append(
                f"RFC {rfc} reviewed contract has no completion denominator rows"
            )
        if record_stages is None:
            record_path = root / "docs" / "rfcs" / f"rfc{rfc}.md"
            try:
                record_text = record_path.read_text(encoding="utf-8")
            except (OSError, UnicodeDecodeError) as error:
                errors.append(f"RFC {rfc} live record cannot be read: {error}")
                continue
            record_stage = metadata_for(record_text).get(
                "Normative inventory", ""
            )
        else:
            record_stage = record_stages.get(rfc, "")
        if record_stage not in {"reviewed", "complete"}:
            errors.append(
                f"RFC {rfc} live normative inventory stage is {record_stage!r}; "
                "closure requires reviewed or complete"
            )
    return errors


def _valid_review_timestamp(value: object) -> bool:
    if not isinstance(value, str) or re.fullmatch(
        r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z", value
    ) is None:
        return False
    try:
        datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ")
    except ValueError:
        return False
    return True


def normalized_reviewer_id(value: object) -> str | None:
    if not isinstance(value, str):
        return None
    normalized = value.strip().casefold()
    if (
        len(normalized) < 3
        or normalized in PLACEHOLDER_REVIEW_VALUES
        or re.fullmatch(r"[a-z0-9][a-z0-9._:@/-]*", normalized) is None
    ):
        return None
    return normalized


def validate_affected_rfcs(value: object, label: str) -> list[str]:
    """Fail closed before comparing an untrusted affected-RFC list."""

    if not isinstance(value, list):
        return [f"{label} affected_rfcs must be a JSON array"]
    errors: list[str] = []
    seen: set[int] = set()
    validated: list[int] = []
    for index, item in enumerate(value):
        item_label = f"{label} affected_rfcs[{index}]"
        if isinstance(item, bool) or not isinstance(item, int) or item <= 0:
            errors.append(
                f"{item_label} must be a positive non-Boolean integer"
            )
            continue
        if item in seen:
            errors.append(f"{item_label} duplicates RFC {item}")
            continue
        seen.add(item)
        validated.append(item)
    if errors:
        return errors
    expected = list(INVENTORY_CONTRACT_RFCS)
    if validated != expected:
        errors.append(
            f"{label} affected_rfcs must exactly equal the request candidate set "
            f"{expected}; additions require request generation with all added RFC "
            "contracts and records"
        )
    return errors


def validate_closure_receipt(
    root: Path,
    receipt: object,
    implementation_commit: str,
    contracts: dict[int, InventoryContract] | None = None,
) -> list[str]:
    if not isinstance(receipt, dict):
        return ["closure receipt must be a JSON object"]
    errors: list[str] = []
    if set(receipt) != {"schema", "request", "reviews"}:
        errors.append(
            "closure receipt fields must be exactly 'schema', 'request', and 'reviews'"
        )
    if receipt.get("schema") != CLOSURE_RECEIPT_SCHEMA:
        errors.append(f"closure receipt schema must be {CLOSURE_RECEIPT_SCHEMA!r}")
    request = receipt.get("request")
    errors.extend(
        validate_closure_request(
            root, request, implementation_commit, contracts
        )
    )
    if not isinstance(request, dict):
        return errors
    if request.get("request_phase") != "closure":
        errors.append("pre-closure request cannot verify a closure receipt")
    eligible_contracts = contracts
    if eligible_contracts is None:
        eligible_contracts, contract_errors = load_inventory_contracts(root)
        errors.extend(
            f"closure eligibility contract error: {error}"
            for error in contract_errors
        )
    errors.extend(
        f"closure receipt is ineligible: {error}"
        for error in closure_eligibility_errors(root, eligible_contracts)
    )
    canonical_digest = request.get("canonical_digest")
    reviews = receipt.get("reviews")
    if not isinstance(reviews, list):
        errors.append("closure receipt reviews must be a JSON array")
        return errors
    by_kind: dict[str, dict[str, object]] = {}
    for index, review in enumerate(reviews):
        label = f"closure receipt review[{index}]"
        if not isinstance(review, dict):
            errors.append(f"{label} must be a JSON object")
            continue
        kind = review.get("kind")
        if not isinstance(kind, str) or kind not in REQUIRED_REVIEW_KINDS:
            errors.append(f"{label} has invalid kind {kind!r}")
            continue
        required_fields = set(COMMON_REVIEW_FIELDS)
        if kind == "affected-rfc":
            required_fields.add("affected_rfcs")
        if set(review) != required_fields:
            errors.append(
                f"{label} fields must be exactly "
                + ", ".join(sorted(required_fields))
            )
        if kind in by_kind:
            errors.append(f"{label} duplicates review kind {kind!r}")
        by_kind[kind] = review
        reviewer_id = review.get("reviewer_id")
        normalized_id = normalized_reviewer_id(reviewer_id)
        if normalized_id is None:
            errors.append(
                f"{label} reviewer_id must be a non-placeholder stable identifier"
            )
        elif reviewer_id != normalized_id:
            errors.append(
                f"{label} reviewer_id must be canonical strip().casefold() form"
            )
        if not _valid_review_timestamp(review.get("reviewed_at")):
            errors.append(f"{label} reviewed_at must be strict UTC RFC3339")
        if review.get("implementation_commit") != implementation_commit:
            errors.append(f"{label} is not bound to the exact implementation commit")
        if review.get("canonical_digest") != canonical_digest:
            errors.append(f"{label} is not bound to the canonical request digest")
        if review.get("verdict") != "accepted":
            errors.append(f"{label} verdict must be 'accepted' before closure")
        if kind == "affected-rfc":
            errors.extend(validate_affected_rfcs(review.get("affected_rfcs"), label))
    missing_reviews = sorted(REQUIRED_REVIEW_KINDS - set(by_kind))
    if missing_reviews:
        errors.append(
            "closure receipt is missing required human/independent reviews: "
            + ", ".join(missing_reviews)
        )
    code_reviewer = normalized_reviewer_id(
        by_kind.get("code-security-api", {}).get("reviewer_id")
    )
    standards_reviewer = normalized_reviewer_id(
        by_kind.get("standards-spec", {}).get("reviewer_id")
    )
    if code_reviewer is not None and code_reviewer == standards_reviewer:
        errors.append(
            "code-security-api and standards-spec normalized reviewer IDs are not independent"
        )
    return errors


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
    if contains_encoded_url_delimiter(locator):
        errors.append(
            f"{label}: Locator must not use percent-encoded structural URL delimiters"
        )
    if not is_exact_manifest_locator(locator, expected_rfc, kind):
        errors.append(
            f"{label}: Locator must be an exact official RFC {expected_rfc} locator for Kind {kind!r}"
        )
    elif kind == "erratum":
        erratum_id = erratum_id_from_locator(locator)
        if erratum_id not in RFC_ERRATA[expected_rfc]:
            errors.append(
                f"{label}: erratum EID {erratum_id} is not cataloged for RFC {expected_rfc}"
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
    upstream_status = strip_code(entry.fields["Upstream status"]).lower()
    if upstream_status not in UPSTREAM_STATUSES:
        errors.append(
            f"{label}: invalid Upstream status {upstream_status!r}; expected one of {sorted(UPSTREAM_STATUSES)}"
        )
    local_treatment = strip_code(entry.fields["Local treatment"]).lower()
    if local_treatment not in LOCAL_TREATMENTS:
        errors.append(
            f"{label}: invalid Local treatment {local_treatment!r}; expected one of {sorted(LOCAL_TREATMENTS)}"
        )
    if (
        assessment == "reviewed"
        and (
            upstream_status == "unassessed"
            or local_treatment == "pending"
        )
    ):
        errors.append(
            f"{label}: reviewed Assessment requires non-WIP provenance; "
            "Upstream status must not be 'unassessed' and Local treatment "
            "must not be 'pending'"
        )
    if (
        upstream_status in UPSTREAM_STATUSES
        and local_treatment in LOCAL_TREATMENTS
    ):
        if upstream_status == "unassessed":
            if local_treatment != "pending":
                errors.append(
                    f"{label}: Upstream status 'unassessed' requires Local "
                    f"treatment 'pending', found {local_treatment!r}"
                )
        else:
            expected_treatment = UPSTREAM_LOCAL_TREATMENTS[upstream_status]
            if local_treatment != expected_treatment:
                errors.append(
                    f"{label}: Upstream status {upstream_status!r} requires "
                    f"Local treatment {expected_treatment!r}, found "
                    f"{local_treatment!r}"
                )
        if kind in KIND_UPSTREAM_STATUSES and upstream_status != "unassessed":
            allowed_statuses = KIND_UPSTREAM_STATUSES[kind]
            if upstream_status not in allowed_statuses:
                errors.append(
                    f"{label}: Kind {kind!r} does not permit Upstream status "
                    f"{upstream_status!r}; expected one of "
                    f"{sorted(allowed_statuses)!r} or WIP 'unassessed'"
                )
    if not has_concrete_reason(entry.fields["Notes"]):
        errors.append(f"{label}: Notes must contain a concrete assessment note")
    return errors


def contains_encoded_url_delimiter(value: str) -> bool:
    return ENCODED_URL_DELIMITER_RE.search(strip_code(value)) is not None


def normalized_official_locator(value: str) -> str:
    parsed = urlsplit(strip_code(value))
    scheme = parsed.scheme.lower()
    host = parsed.netloc.lower()
    path = parsed.path.rstrip("/") or "/"
    return f"{scheme}://{host}{path}" + (f"#{parsed.fragment}" if parsed.fragment else "")


def is_exact_manifest_locator(locator: str, rfc: int, kind: str) -> bool:
    raw = strip_code(locator)
    if contains_encoded_url_delimiter(raw):
        return False
    parsed = urlsplit(raw)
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
    if kind == "update":
        return re.fullmatch(
            r"https://www\.rfc-editor\.org/rfc/rfc\d{4}\.html#section-[A-Za-z0-9.]+",
            normalized,
        ) is not None
    if kind in {"normative-reference", "informative-reference"}:
        if normalized == "https://www.w3.org/TR/xmlschema11-2#dateTime":
            return True
        return re.fullmatch(
            r"https://www\.rfc-editor\.org/rfc/rfc\d{4}\.html"
            r"(?:#(?:name-[a-z0-9.-]+|section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+))?",
            normalized,
        ) is not None
    if kind in {
        "front-matter",
        "back-matter",
    }:
        return re.fullmatch(
            re.escape(document) + r"#(?:name-[a-z0-9.-]+|section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+)",
            normalized,
        ) is not None
    return False


def erratum_id_from_locator(locator: str) -> int | None:
    match = re.fullmatch(
        r"https://www\.rfc-editor\.org/errata/eid([1-9]\d*)",
        normalized_official_locator(locator),
    )
    return int(match.group(1)) if match is not None else None


def _mask_inline_code(text: str) -> str:
    chars = list(text)
    index = 0
    while index < len(text):
        if text[index] != "`":
            index += 1
            continue
        run_end = index + 1
        while run_end < len(text) and text[run_end] == "`":
            run_end += 1
        delimiter = text[index:run_end]
        close = text.find(delimiter, run_end)
        while close >= 0:
            before = text[close - 1] if close > 0 else ""
            after_index = close + len(delimiter)
            after = text[after_index] if after_index < len(text) else ""
            if before != "`" and after != "`":
                _mask_range(chars, index, after_index)
                index = after_index
                break
            close = text.find(delimiter, close + 1)
        else:
            index = run_end
    return "".join(chars)


def _is_escaped(text: str, index: int) -> bool:
    backslashes = 0
    index -= 1
    while index >= 0 and text[index] == "\\":
        backslashes += 1
        index -= 1
    return backslashes % 2 == 1


def _link_destination(payload: str) -> str | None:
    payload = payload.strip()
    if not payload:
        return None
    if payload.startswith("<"):
        close = payload.find(">")
        if close < 0:
            return None
        return payload[1:close]

    index = 0
    nested = 0
    while index < len(payload):
        char = payload[index]
        if char == "\\" and index + 1 < len(payload):
            index += 2
            continue
        if char.isspace() and nested == 0:
            break
        if char == "(":
            nested += 1
        elif char == ")":
            if nested == 0:
                break
            nested -= 1
        index += 1
    return payload[:index] or None


def markdown_link_destinations(text: str) -> list[str]:
    """Extract live inline-link destinations from dependency-free Markdown."""

    visible = _mask_inline_code(live_markdown_text(text))
    destinations: list[str] = []
    index = 0
    while index < len(visible):
        if visible[index] != "[" or _is_escaped(visible, index):
            index += 1
            continue
        label_end = index + 1
        while label_end < len(visible):
            if visible[label_end] == "]" and not _is_escaped(visible, label_end):
                break
            label_end += 1
        if label_end >= len(visible) or label_end + 1 >= len(visible):
            index += 1
            continue
        if visible[label_end + 1] != "(":
            index = label_end + 1
            continue
        payload_start = label_end + 2
        cursor = payload_start
        depth = 0
        while cursor < len(visible):
            char = visible[cursor]
            if char == "\\" and cursor + 1 < len(visible):
                cursor += 2
                continue
            if char == "(":
                depth += 1
            elif char == ")":
                if depth == 0:
                    destination = _link_destination(visible[payload_start:cursor])
                    if destination is not None:
                        destinations.append(destination)
                    index = cursor + 1
                    break
                depth -= 1
            cursor += 1
        else:
            index += 1
    return destinations


def _local_link_parts(raw: str) -> tuple[str, str]:
    path_text, separator, fragment = raw.partition("#")
    return unquote(path_text), unquote(fragment) if separator else ""


def local_link_targets(source: Path, text: str) -> list[Path]:
    targets: list[Path] = []
    for raw in markdown_link_destinations(text):
        target, _ = _local_link_parts(raw)
        if not target or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
            continue
        targets.append((source.parent / target).resolve())
    return targets


def local_links(source: Path, text: str) -> list[LocalLink]:
    links: list[LocalLink] = []
    for raw in markdown_link_destinations(text):
        path_text, fragment = _local_link_parts(raw)
        if not path_text or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", path_text):
            continue
        links.append(
            LocalLink(
                path=(source.parent / path_text).resolve(),
                fragment=fragment,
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
        if contains_encoded_url_delimiter(locator):
            errors.append(
                f"{label}: Cross-RFC relationship locator must not use "
                "percent-encoded structural URL delimiters"
            )
            continue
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
        line_count = len(path.read_bytes().splitlines())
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


def _rust_quoted_token(
    text: str, start: int, line: int, kind: str
) -> tuple[RustToken | None, int, int, bool]:
    quote = text[start]
    cursor = start + 1
    value_start = cursor
    simple = True
    while cursor < len(text):
        char = text[cursor]
        if char == "\n":
            line += 1
            cursor += 1
            continue
        if char == "\\":
            simple = False
            if cursor + 1 >= len(text):
                return None, cursor, line, False
            if text[cursor + 1] == "\n":
                line += 1
            cursor += 2
            continue
        if char == quote:
            value = text[value_start:cursor] if simple else ""
            return RustToken(kind=kind, value=value, line=line), cursor + 1, line, True
        cursor += 1
    return None, cursor, line, False


def _rust_char_end(text: str, start: int) -> int | None:
    cursor = start + 1
    if cursor >= len(text) or text[cursor] in {"'", "\r", "\n"}:
        return None
    if text[cursor] == "\\":
        cursor += 1
        if cursor >= len(text) or text[cursor] in "\r\n":
            return None
        if text[cursor] == "u" and cursor + 1 < len(text) and text[cursor + 1] == "{":
            close_brace = text.find("}", cursor + 2)
            if close_brace < 0:
                return None
            cursor = close_brace + 1
        else:
            cursor += 1
    else:
        cursor += 1
    return cursor + 1 if cursor < len(text) and text[cursor] == "'" else None


def _rust_raw_token(
    text: str, start: int, line: int
) -> tuple[RustToken | None, int, int, bool] | None:
    cursor = start
    if text.startswith(("br", "rb"), cursor):
        cursor += 2
        kind = "byte_raw_string"
    elif text.startswith("r", cursor):
        cursor += 1
        kind = "raw_string"
    else:
        return None
    hashes_start = cursor
    while cursor < len(text) and text[cursor] == "#":
        cursor += 1
    if cursor >= len(text) or text[cursor] != '"':
        return None
    hashes = text[hashes_start:cursor]
    terminator = '"' + hashes
    content_start = cursor + 1
    close = text.find(terminator, content_start)
    if close < 0:
        return None, len(text), line + text[content_start:].count("\n"), False
    value = text[content_start:close]
    return (
        RustToken(kind=kind, value=value, line=line),
        close + len(terminator),
        line + value.count("\n"),
        True,
    )


def rust_tokens(text: str) -> tuple[list[RustToken], bool]:
    """Lex enough Rust to identify real literal include macros conservatively."""

    tokens: list[RustToken] = []
    cursor = 0
    line = 1
    while cursor < len(text):
        char = text[cursor]
        if char in " \t\r":
            cursor += 1
            continue
        if char == "\n":
            line += 1
            cursor += 1
            continue
        if text.startswith("//", cursor):
            newline = text.find("\n", cursor + 2)
            cursor = len(text) if newline < 0 else newline
            continue
        if text.startswith("/*", cursor):
            depth = 1
            cursor += 2
            while cursor < len(text) and depth:
                if text.startswith("/*", cursor):
                    depth += 1
                    cursor += 2
                elif text.startswith("*/", cursor):
                    depth -= 1
                    cursor += 2
                else:
                    if text[cursor] == "\n":
                        line += 1
                    cursor += 1
            if depth:
                return tokens, False
            continue

        raw = _rust_raw_token(text, cursor, line)
        if raw is not None:
            token, cursor, line, valid = raw
            if not valid:
                return tokens, False
            if token is not None:
                tokens.append(token)
            continue

        if text.startswith('b"', cursor):
            token, cursor, line, valid = _rust_quoted_token(
                text, cursor + 1, line, "byte_string"
            )
            if not valid:
                return tokens, False
            if token is not None:
                tokens.append(token)
            continue
        if text.startswith("b'", cursor):
            char_end = _rust_char_end(text, cursor + 1)
            if char_end is None:
                return tokens, False
            cursor = char_end
            continue
        if char == '"':
            token, cursor, line, valid = _rust_quoted_token(
                text, cursor, line, "string"
            )
            if not valid:
                return tokens, False
            if token is not None:
                tokens.append(token)
            continue
        if char == "'":
            char_end = _rust_char_end(text, cursor)
            if char_end is not None:
                cursor = char_end
            else:
                cursor += 1
                while cursor < len(text) and (
                    text[cursor].isalnum() or text[cursor] == "_"
                ):
                    cursor += 1
            continue
        if char.isalpha() or char == "_":
            end = cursor + 1
            while end < len(text) and (text[end].isalnum() or text[end] == "_"):
                end += 1
            tokens.append(
                RustToken(kind="identifier", value=text[cursor:end], line=line)
            )
            cursor = end
            continue
        if char in "!(),":
            tokens.append(RustToken(kind=char, value=char, line=line))
        cursor += 1
    return tokens, True


def test_locator_consumes_fixture(test: LocalLink, fixture: LocalLink) -> bool:
    line_match = re.fullmatch(r"L([1-9]\d*)", test.fragment)
    if line_match is None:
        return False
    try:
        text = test.path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return False
    tokens, valid = rust_tokens(text)
    if not valid:
        return False
    linked_line = int(line_match.group(1))
    for index, token in enumerate(tokens):
        if (
            token.kind != "identifier"
            or token.value not in {"include_str", "include_bytes"}
            or token.line != linked_line
        ):
            continue
        candidate = tokens[index : index + 5]
        if [item.kind for item in candidate] != ["identifier", "!", "(", "string", ")"]:
            continue
        consumed_path = (test.path.parent / candidate[3].value).resolve()
        if consumed_path == fixture.path:
            return True
    return False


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
    if contains_encoded_url_delimiter(source):
        errors.append(
            f"{label}: Source must not use percent-encoded structural URL delimiters"
        )
    if source_pattern.fullmatch(source) is None:
        errors.append(f"{label}: Source must be an exact section/appendix URL in RFC {expected_rfc}")

    if not has_concrete_reason(card.fields["Actor"]):
        errors.append(f"{label}: Actor must identify the responsible protocol role")

    keyword = strip_code(card.fields["Original keyword"]).upper()
    level = strip_code(card.fields["Canonical level"]).lower()
    allowed_levels = KEYWORD_LEVELS.get(keyword)
    if allowed_levels is None:
        errors.append(f"{label}: invalid Original keyword {keyword!r}")
    elif level not in allowed_levels:
        errors.append(
            f"{label}: canonical level {level!r} does not match original keyword {keyword!r}"
        )

    category_values = {
        item.strip().lower()
        for item in re.split(
            r"\s*,\s*", strip_code(card.fields["Requirement categories"])
        )
        if item.strip()
    }
    invalid_categories = category_values - REQUIREMENT_CATEGORIES
    if not category_values or invalid_categories:
        errors.append(
            f"{label}: invalid Requirement categories "
            f"{sorted(invalid_categories or category_values)!r}"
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
            root / "docs" / "rfcs",
        ),
        "Implementation": (root / "src", root / "scripts"),
        "Tests": (root / "tests", root / "scripts" / "tests"),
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


def _normalized_completion_value(field: str, value: str) -> str:
    if field == "Source":
        return normalized_official_locator(value)
    if field in {
        "Original keyword",
        "Canonical level",
        "Owner",
        "Enforcement",
    }:
        return strip_code(value)
    if field == "Requirement categories":
        categories = {
            category.strip().lower()
            for category in re.split(r"\s*,\s*", strip_code(value))
            if category.strip()
        }
        return ",".join(sorted(categories))
    return value.strip()


def validate_completion_card_semantics(
    path: Path,
    cards: list[RequirementCard],
    contract: InventoryContract,
) -> list[str]:
    """Bind every reviewed/complete card semantic to the human denominator."""

    errors: list[str] = []
    card_contracts = contract.completion_card_contracts
    for card in cards:
        expected_fields = card_contracts.get(card.identifier)
        if expected_fields is None:
            errors.append(
                f"{path}: reviewed requirement card {card.identifier} is absent "
                "from the human completion denominator"
            )
            continue
        for field in COMPLETION_SEMANTIC_FIELDS:
            actual = _normalized_completion_value(
                field, card.fields.get(field, "")
            )
            expected = _normalized_completion_value(
                field, expected_fields.get(field, "")
            )
            if actual != expected:
                errors.append(
                    f"{path}: reviewed requirement contract {card.identifier} "
                    f"field {field} must be {expected!r}, found {actual!r}"
                )
    return errors


def _contains_source_part_id(notes: str, identifier: str) -> bool:
    return re.search(
        rf"(?<![A-Za-z0-9.-]){re.escape(identifier)}(?![A-Za-z0-9.-])",
        notes,
    ) is not None


def validate_reviewed_source_domains(
    path: Path,
    manifest: list[SourceManifestEntry],
    contract: InventoryContract,
) -> list[str]:
    """Reconcile every frozen source domain to reviewed live evidence."""

    reviewed_entries = [
        entry
        for entry in manifest
        if strip_code(entry.fields.get("Assessment", "")).lower() == "reviewed"
    ]
    errors: list[str] = []
    source_parts = contract.data.get("source_parts", [])
    if not isinstance(source_parts, list):
        return [f"{path}: reviewed source-part contract is not a JSON array"]
    for row in source_parts:
        if not isinstance(row, list) or len(row) not in {3, 4}:
            continue
        identifier, kind, locator = str(row[0]), str(row[1]), str(row[2])
        normalized_locator = normalized_official_locator(locator)
        reconciled = False
        for entry in reviewed_entries:
            entry_kind = strip_code(entry.fields.get("Kind", "")).lower()
            entry_locator = normalized_official_locator(
                entry.fields.get("Locator", "")
            )
            if kind == "section":
                if entry_kind == "section" and entry_locator == normalized_locator:
                    reconciled = True
                    break
                continue
            if entry_kind == kind and entry_locator == normalized_locator:
                reconciled = True
                break
            if (
                kind in {"front-matter", "back-matter"}
                and entry_kind == "document"
                and entry_locator == normalized_locator
                and _contains_source_part_id(
                    entry.fields.get("Notes", ""), identifier
                )
            ):
                reconciled = True
                break
        if not reconciled:
            errors.append(
                f"{path}: RFC {contract.rfc} source part is not reconciled to a "
                f"reviewed live manifest entry or explicit grouped surrogate: "
                f"{identifier} ({locator})"
            )

    def reviewed_locators(kind: str) -> set[str]:
        return {
            normalized_official_locator(entry.fields.get("Locator", ""))
            for entry in reviewed_entries
            if strip_code(entry.fields.get("Kind", "")).lower() == kind
        }

    def reviewed_provenance(kind: str) -> dict[str, tuple[str, str]]:
        return {
            normalized_official_locator(entry.fields.get("Locator", "")): (
                strip_code(entry.fields.get("Upstream status", "")).lower(),
                strip_code(entry.fields.get("Local treatment", "")).lower(),
            )
            for entry in reviewed_entries
            if strip_code(entry.fields.get("Kind", "")).lower() == kind
        }

    expected_sections = {
        normalized_official_locator(str(row[2]))
        for row in source_parts
        if isinstance(row, list) and len(row) in {3, 4} and row[1] == "section"
    }
    extra_sections = sorted(reviewed_locators("section") - expected_sections)
    for locator in extra_sections:
        errors.append(
            f"{path}: RFC {contract.rfc} reviewed source part is outside the "
            f"frozen source_parts domain: {locator}"
        )

    expected_references = {
        normalized_official_locator(str(locator))
        for locator in contract.data.get("normative_references", [])
    }
    actual_references = reviewed_locators("normative-reference")
    for locator in sorted(expected_references - actual_references):
        errors.append(
            f"{path}: RFC {contract.rfc} normative reference is missing from "
            f"the reviewed live manifest: {locator}"
        )
    for locator in sorted(actual_references - expected_references):
        errors.append(
            f"{path}: RFC {contract.rfc} reviewed normative reference is "
            f"outside the frozen domain: {locator}"
        )
    reference_provenance = reviewed_provenance("normative-reference")
    expected_reference_provenance = ("incorporated-normative", "boundary")
    for locator in sorted(expected_references & actual_references):
        if reference_provenance[locator] != expected_reference_provenance:
            errors.append(
                f"{path}: RFC {contract.rfc} normative reference provenance "
                f"must be exactly {expected_reference_provenance!r} for "
                f"{locator}, found {reference_provenance[locator]!r}"
            )

    update_rows = contract.data.get("updates", [])
    expected_updates = {
        normalized_official_locator(str(row[0]))
        for row in update_rows
        if isinstance(row, list) and len(row) == 2
    }
    actual_updates = reviewed_locators("update")
    for locator in sorted(expected_updates - actual_updates):
        errors.append(
            f"{path}: RFC {contract.rfc} standards-track update is missing "
            f"from the reviewed live manifest: {locator}"
        )
    for locator in sorted(actual_updates - expected_updates):
        errors.append(
            f"{path}: RFC {contract.rfc} reviewed standards-track update is "
            f"outside the frozen domain: {locator}"
        )
    update_provenance = reviewed_provenance("update")
    expected_update_provenance = ("standards-track-update", "boundary")
    for locator in sorted(expected_updates & actual_updates):
        if update_provenance[locator] != expected_update_provenance:
            errors.append(
                f"{path}: RFC {contract.rfc} standards-track update provenance "
                f"must be exactly {expected_update_provenance!r} for {locator}, "
                f"found {update_provenance[locator]!r}"
            )

    errata_rows = contract.data.get("errata", [])
    expected_errata = {
        f"https://www.rfc-editor.org/errata/eid{row[0]}": (
            str(row[1]),
            str(row[2]),
        )
        for row in errata_rows
        if isinstance(row, list) and len(row) == 3
    }
    actual_errata: dict[str, tuple[str, str]] = {}
    for entry in reviewed_entries:
        if strip_code(entry.fields.get("Kind", "")).lower() != "erratum":
            continue
        locator = normalized_official_locator(entry.fields.get("Locator", ""))
        actual_errata[locator] = (
            strip_code(entry.fields.get("Upstream status", "")).lower(),
            strip_code(entry.fields.get("Local treatment", "")).lower(),
        )
    for locator in sorted(set(expected_errata) - set(actual_errata)):
        errors.append(
            f"{path}: RFC {contract.rfc} erratum is missing from the reviewed "
            f"live manifest: {locator}"
        )
    for locator in sorted(set(actual_errata) - set(expected_errata)):
        errors.append(
            f"{path}: RFC {contract.rfc} reviewed erratum is outside the "
            f"frozen domain: {locator}"
        )
    for locator in sorted(set(expected_errata) & set(actual_errata)):
        if actual_errata[locator] != expected_errata[locator]:
            errors.append(
                f"{path}: RFC {contract.rfc} erratum provenance must be exactly "
                f"{expected_errata[locator]!r} for {locator}, found "
                f"{actual_errata[locator]!r}"
            )
    return errors


def validate_expected_inventory(
    path: Path,
    rfc: int,
    manifest: list[SourceManifestEntry],
    cards: list[RequirementCard],
    contract: InventoryContract | None,
    inventory_stage: str | None = None,
) -> list[str]:
    """Reconcile a tracked record with its declarative inventory contract."""

    if contract is None:
        return []

    errors: list[str] = []
    by_source_id = {entry.identifier: entry for entry in manifest}
    for identifier, source_contract in contract.source_contracts.items():
        entry = by_source_id.get(identifier)
        if entry is None:
            errors.append(
                f"{path}: RFC {rfc} expected source ID is missing: "
                f"{identifier} (Locator {source_contract['Locator']!r})"
            )
            continue
        for field, expected_value in source_contract.items():
            actual = strip_code(entry.fields.get(field, ""))
            if field == "Locator":
                actual = normalized_official_locator(actual)
                expected_value = normalized_official_locator(expected_value)
            else:
                actual = actual.lower()
            if actual != expected_value:
                errors.append(
                    f"{path}: RFC {rfc} source contract {identifier} field "
                    f"{field} must be {expected_value!r}, found {actual!r}"
                )

    by_card_id = {card.identifier: card for card in cards}
    for identifier, card_contract in contract.present_card_contracts.items():
        card = by_card_id.get(identifier)
        if card is None:
            errors.append(
                f"{path}: RFC {rfc} expected present requirement ID is "
                f"missing: {identifier}"
            )
            continue
        label = f"{path}: RFC {rfc} requirement contract {identifier}"
        for field in ("Source", "Original keyword", "Canonical level"):
            expected_value = card_contract[field]
            actual = strip_code(card.fields.get(field, ""))
            if field == "Source":
                actual = normalized_official_locator(actual)
                expected_value = normalized_official_locator(expected_value)
            if actual != expected_value:
                errors.append(
                    f"{label} field {field} must be {expected_value!r}, "
                    f"found {actual!r}"
                )
        actual_categories = frozenset(
            category.strip().lower()
            for category in re.split(
                r"\s*,\s*",
                strip_code(card.fields.get("Requirement categories", "")),
            )
            if category.strip()
        )
        expected_categories = card_contract["Requirement categories"]
        if actual_categories != expected_categories:
            errors.append(
                f"{label} field Requirement categories must be exactly "
                f"{sorted(expected_categories)!r}, found "
                f"{sorted(actual_categories)!r}"
            )
        expected_relationships = card_contract.get("Cross-RFC relationships")
        if (
            expected_relationships is not None
            and card.fields.get("Cross-RFC relationships", "").strip()
            != expected_relationships
        ):
            errors.append(
                f"{label} field Cross-RFC relationships must be "
                f"{expected_relationships!r}, found "
                f"{card.fields.get('Cross-RFC relationships', '').strip()!r}"
            )

    requirement_sources = contract.candidate_requirement_sources
    for card in cards:
        expected_source = requirement_sources.get(card.identifier)
        if expected_source is None:
            continue
        actual_source = normalized_official_locator(
            card.fields.get("Source", "")
        )
        if actual_source != normalized_official_locator(expected_source):
            errors.append(
                f"{path}: RFC {rfc} baseline requirement {card.identifier} "
                f"Source must be {expected_source!r}, found {actual_source!r}"
            )

    if inventory_stage in {"reviewed", "complete"}:
        if contract.stage != "reviewed" or not contract.completion_rows:
            errors.append(
                f"{path}: RFC {rfc} {inventory_stage} normative inventory "
                "requires a separate human-reviewed completion denominator; "
                "candidate baseline rows cannot self-certify completion"
            )
        else:
            errors.extend(
                validate_completion_card_semantics(path, cards, contract)
            )
        errors.extend(validate_reviewed_source_domains(path, manifest, contract))

    return errors


def validate_completion_requirement_ids(
    path: Path,
    rfc: int,
    card_ids: set[str],
    denominator: frozenset[str],
) -> list[str]:
    """Require exact card membership in a frozen completion denominator."""

    errors = [
        f"{path}: RFC {rfc} complete normative inventory is missing "
        f"denominator requirement ID: {identifier}"
        for identifier in sorted(denominator - card_ids)
    ]
    errors.extend(
        f"{path}: RFC {rfc} complete normative inventory contains requirement "
        f"ID outside the frozen denominator: {identifier}"
        for identifier in sorted(card_ids - denominator)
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

    inventory_contracts, contract_errors = load_inventory_contracts(root)
    errors.extend(contract_errors)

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

        audited_commit = metadata.get("Audited implementation commit", "")
        if (
            audited_commit.lower() not in PLACEHOLDER_REVIEW_VALUES
            and re.fullmatch(r"[0-9a-f]{40}", audited_commit) is None
        ):
            errors.append(
                f"{path}: Audited implementation commit must be a full "
                "40-character lowercase hexadecimal Git SHA or unavailable"
            )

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
        errors.extend(
            validate_expected_inventory(
                path,
                rfc,
                manifest,
                cards,
                inventory_contracts.get(rfc),
                metadata.get("Normative inventory"),
            )
        )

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
        if metadata.get("Errata review") == "complete":
            erratum_entries = [
                entry
                for entry in manifest
                if strip_code(entry.fields.get("Kind", "")).lower() == "erratum"
            ]
            recorded_errata = {
                erratum_id
                for entry in erratum_entries
                if (
                    erratum_id := erratum_id_from_locator(
                        entry.fields.get("Locator", "")
                    )
                )
                is not None
            }
            non_reviewed_errata = [
                entry.identifier
                for entry in erratum_entries
                if strip_code(entry.fields.get("Assessment", "")).lower() != "reviewed"
            ]
            if non_reviewed_errata:
                errors.append(
                    f"{path}: complete Errata review requires every erratum manifest "
                    f"entry to be reviewed: {', '.join(non_reviewed_errata)}"
                )
            missing_errata = sorted(RFC_ERRATA[rfc] - recorded_errata)
            extra_errata = sorted(recorded_errata - RFC_ERRATA[rfc])
            if missing_errata:
                errors.append(
                    f"{path}: complete Errata review is missing cataloged RFC {rfc} "
                    f"EIDs: {', '.join(str(item) for item in missing_errata)}"
                )
            if extra_errata:
                errors.append(
                    f"{path}: complete Errata review contains EIDs not cataloged for "
                    f"RFC {rfc}: {', '.join(str(item) for item in extra_errata)}"
                )
        if inventory == "not-assessed":
            if cards:
                errors.append(
                    f"{path}: not-assessed inventory must not contain requirement "
                    "cards; promote it to candidate before adding the first card"
                )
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
                "Audited implementation commit": metadata.get(
                    "Audited implementation commit", ""
                ),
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
            inventory_contract = inventory_contracts.get(rfc)
            if (
                inventory_contract is not None
                and inventory_contract.stage == "reviewed"
                and inventory_contract.completion_rows
            ):
                denominator = inventory_contract.completion_requirement_ids
                card_ids = {card.identifier for card in cards}
                errors.extend(
                    validate_completion_requirement_ids(
                        path, rfc, card_ids, denominator
                    )
                )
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
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--emit-closure-request",
        action="store_true",
        help="emit canonical RFC 7643/7644 review request JSON for clean HEAD",
    )
    mode.add_argument(
        "--verify-closure-receipt",
        type=Path,
        help="verify an external human review receipt JSON file",
    )
    parser.add_argument(
        "--implementation-commit",
        help="exact 40-character lowercase Git HEAD bound into closure evidence",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    root = args.root.resolve()
    errors = check_repository(root)
    if errors:
        print("RFC traceability structure is invalid:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        print(
            "This check is structural only; passing it does not prove semantic RFC conformance.",
            file=sys.stderr,
        )
        return 1

    if args.emit_closure_request or args.verify_closure_receipt is not None:
        implementation_commit = args.implementation_commit or ""
        if re.fullmatch(r"[0-9a-f]{40}", implementation_commit) is None:
            print(
                "closure mode requires --implementation-commit with the exact "
                "40-character lowercase Git SHA",
                file=sys.stderr,
            )
            return 2
        contracts, contract_errors = load_inventory_contracts(root)
        if contract_errors:
            for error in contract_errors:
                print(error, file=sys.stderr)
            return 1
        if args.emit_closure_request:
            try:
                request = closure_request_for_repository(
                    root, implementation_commit, contracts
                )
            except ValueError as error:
                print(
                    f"cannot emit RFC closure request: {error}",
                    file=sys.stderr,
                )
                return 2
            print(
                json.dumps(
                    request, ensure_ascii=False, indent=2, sort_keys=True
                )
            )
            return 0
        receipt_path = args.verify_closure_receipt
        try:
            receipt = strict_json_loads(receipt_path.read_text(encoding="utf-8"))
        except (
            DuplicateJsonKeyError,
            OSError,
            UnicodeDecodeError,
            json.JSONDecodeError,
        ) as error:
            print(f"cannot read closure receipt {receipt_path}: {error}", file=sys.stderr)
            return 2
        receipt_errors = validate_closure_receipt(
            root, receipt, implementation_commit, contracts
        )
        if receipt_errors:
            print("RFC closure receipt is invalid:", file=sys.stderr)
            for error in receipt_errors:
                print(f"- {error}", file=sys.stderr)
            return 1
        print("RFC closure receipt is structurally valid for the exact commit.")
        print("Human verdicts remain authoritative; this command cannot create them.")
        return 0

    print("RFC traceability structure is valid.")
    print("Structural validation only; semantic RFC conformance still requires human audit.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
