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

RFC_ERRATA_STATUS = {
    7642: {
        7696: "verified",
        8326: "held-for-document-update",
        8470: "held-for-document-update",
    },
    7643: {
        4979: "rejected",
        5368: "verified",
        5606: "verified",
        5607: "verified",
        5990: "verified",
        5991: "verified",
        5999: "reported",
        6000: "reported",
        6001: "held-for-document-update",
        6004: "verified",
        6005: "held-for-document-update",
        6007: "reported",
        6011: "reported",
        6403: "held-for-document-update",
        6438: "rejected",
        6727: "verified",
        7522: "verified",
        7921: "rejected",
        8011: "reported",
        8279: "held-for-document-update",
        8280: "held-for-document-update",
        8281: "held-for-document-update",
        8358: "held-for-document-update",
        8359: "held-for-document-update",
        8360: "rejected",
        8361: "verified",
        8362: "rejected",
        8363: "held-for-document-update",
        8366: "held-for-document-update",
        8415: "verified",
        8417: "verified",
        8418: "held-for-document-update",
        8419: "held-for-document-update",
        8435: "verified",
        8450: "verified",
        8471: "verified",
        8472: "verified",
        8475: "verified",
        8924: "held-for-document-update",
        9018: "reported",
        9190: "reported",
        9292: "reported",
        9293: "reported",
    },
    7644: {
        4670: "held-for-document-update",
        4690: "held-for-document-update",
        4978: "reported",
        5050: "reported",
        5295: "reported",
        6010: "reported",
        6893: "verified",
        7122: "held-for-document-update",
        7319: "reported",
        7322: "reported",
        7898: "verified",
        7916: "verified",
        8057: "reported",
        8084: "held-for-document-update",
        8096: "verified",
        8097: "held-for-document-update",
        8365: "verified",
        8367: "held-for-document-update",
        9309: "reported",
        9310: "reported",
    },
    9865: {
        9171: "reported",
    },
    9944: {},
    9967: {},
}
RFC_ERRATA = {rfc: frozenset(entries) for rfc, entries in RFC_ERRATA_STATUS.items()}
RFC7643_ERRATA_SOURCE_IDS = {
    4979: 31,
    5368: 32,
    5606: 33,
    5607: 34,
    5990: 35,
    5991: 36,
    5999: 37,
    6000: 38,
    6001: 39,
    6004: 40,
    6005: 41,
    6007: 42,
    6011: 43,
    6403: 44,
    6438: 45,
    6727: 46,
    7522: 47,
    7921: 48,
    8011: 49,
    8279: 50,
    8280: 51,
    8281: 52,
    8358: 53,
    8359: 54,
    8360: 55,
    8361: 56,
    8362: 57,
    8363: 58,
    8366: 59,
    8415: 60,
    8417: 61,
    8418: 62,
    8419: 63,
    8435: 64,
    8450: 65,
    8471: 66,
    8472: 67,
    8475: 68,
    8924: 69,
    9018: 70,
    9190: 73,
    9292: 74,
    9293: 75,
}
RFC7643_NORMATIVE_REFERENCE_LOCATORS = tuple(
    f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    for rfc in (
        2119, 2141, 3553, 3629, 3966, 3986, 4647, 4648, 5234,
        5280, 5321, 5646, 6557, 7159, 7231, 7232, 7644,
    )
) + (
    "https://www.w3.org/TR/xmlschema11-2/#dateTime",
)
RFC7643_UPDATE_LOCATORS = (
    "https://www.rfc-editor.org/rfc/rfc9865.html#section-4",
    "https://www.rfc-editor.org/rfc/rfc9967.html#section-4",
)
RFC7643_SOURCE_CONTRACTS = {
    "source-rfc7643-001": {
        "Locator": "https://www.rfc-editor.org/rfc/rfc7643.html",
        "Kind": "document",
        "Upstream status": "base-rfc",
        "Local treatment": "base",
    },
    **{
        f"source-rfc7643-{index:03d}": {
            "Locator": (
                "https://www.rfc-editor.org/rfc/"
                f"rfc7643.html#section-{section}"
            ),
            "Kind": "section",
            "Upstream status": "base-rfc",
            "Local treatment": "base",
        }
        for index, section in enumerate(range(1, 12), start=2)
    },
    **{
        f"source-rfc7643-{index:03d}": {
            "Locator": locator,
            "Kind": "normative-reference",
            "Upstream status": "incorporated-normative",
            "Local treatment": "boundary",
        }
        for index, locator in enumerate(
            RFC7643_NORMATIVE_REFERENCE_LOCATORS, start=13
        )
    },
    **{
        f"source-rfc7643-{index:03d}": {
            "Locator": f"https://www.rfc-editor.org/errata/eid{eid}",
            "Kind": "erratum",
            "Upstream status": RFC_ERRATA_STATUS[7643][eid],
            "Local treatment": UPSTREAM_LOCAL_TREATMENTS[RFC_ERRATA_STATUS[7643][eid]],
        }
        for eid, index in RFC7643_ERRATA_SOURCE_IDS.items()
    },
    **{
        f"source-rfc7643-{index:03d}": {
            "Locator": locator,
            "Kind": "update",
            "Upstream status": "standards-track-update",
            "Local treatment": "boundary",
        }
        for index, locator in enumerate(RFC7643_UPDATE_LOCATORS, start=71)
    },
}
RFC7643_PRESENT_CARD_CONTRACTS = {
    "rfc7643-1.1-001": {
        "Source": "https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1",
        "Original keyword": "NONE",
        "Canonical level": "unkeyed-normative",
        "Requirement categories": frozenset({"unkeyed-prose"}),
        "Cross-RFC relationships": "; ".join(
            f"depends-on | RFC 2119 | "
            f"https://www.rfc-editor.org/rfc/rfc2119.html#section-{section}"
            for section in range(1, 6)
        ),
    },
    "rfc7643-1.1-002": {
        "Source": "https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1",
        "Original keyword": "NONE",
        "Canonical level": "unkeyed-normative",
        "Requirement categories": frozenset(
            {
                "unkeyed-prose",
                "abnf",
                "datatype-definition",
                "schema-metadata",
                "cardinality",
                "cross-field-invariant",
                "discovery-shape",
            }
        ),
    },
    "rfc7643-1.1-003": {
        "Source": "https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1",
        "Original keyword": "NONE",
        "Canonical level": "unkeyed-normative",
        "Requirement categories": frozenset({"project-evidence"}),
    },
    "rfc7643-8-004": {
        "Source": "https://www.rfc-editor.org/rfc/rfc7643.html#section-8",
        "Original keyword": "NONE",
        "Canonical level": "unkeyed-normative",
        "Requirement categories": frozenset({"project-evidence"}),
    },
}
RFC7643_COMPLETION_REQUIREMENT_IDS = frozenset(
    {
        "rfc7643-1.1-001",
        "rfc7643-1.1-002",
        "rfc7643-1.1-003",
        "rfc7643-1.2-001",
        "rfc7643-1.2-002",
        "rfc7643-2-001",
        "rfc7643-2-002",
        "rfc7643-2.1-001",
        "rfc7643-2.1-002",
        "rfc7643-2.2-001",
        "rfc7643-2.2-002",
        "rfc7643-2.2-003",
        "rfc7643-2.2-004",
        "rfc7643-2.3.1-001",
        "rfc7643-2.3.2-001",
        "rfc7643-2.3.3-001",
        "rfc7643-2.3.4-001",
        "rfc7643-2.3.5-001",
        "rfc7643-2.3.5-002",
        "rfc7643-2.3.6-001",
        "rfc7643-2.3.6-002",
        "rfc7643-2.3.7-001",
        "rfc7643-2.3.7-002",
        "rfc7643-2.3.7-003",
        "rfc7643-2.3.8-001",
        "rfc7643-2.3.8-002",
        "rfc7643-2.4-001",
        "rfc7643-2.4-002",
        "rfc7643-2.4-003",
        "rfc7643-2.4-004",
        "rfc7643-2.4-005",
        "rfc7643-2.5-001",
        "rfc7643-2.5-002",
        "rfc7643-3-001",
        "rfc7643-3-002",
        "rfc7643-3-003",
        "rfc7643-3-004",
        "rfc7643-3-005",
        "rfc7643-3-006",
        "rfc7643-3.1-001",
        "rfc7643-3.1-002",
        "rfc7643-3.1-003",
        "rfc7643-3.1-004",
        "rfc7643-3.1-005",
        "rfc7643-3.1-006",
        "rfc7643-3.1-007",
        "rfc7643-3.1-008",
        "rfc7643-3.1-009",
        "rfc7643-3.2-001",
        "rfc7643-3.3-001",
        "rfc7643-3.3-002",
        "rfc7643-3.3-003",
        "rfc7643-4.1.1-001",
        "rfc7643-4.1.1-002",
        "rfc7643-4.1.1-003",
        "rfc7643-4.1.1-004",
        "rfc7643-4.1.1-005",
        "rfc7643-4.1.1-006",
        "rfc7643-4.1.1-007",
        "rfc7643-4.1.1-008",
        "rfc7643-4.1.1-009",
        "rfc7643-4.1.1-010",
        "rfc7643-4.1.1-011",
        "rfc7643-4.1.1-012",
        "rfc7643-4.1.1-013",
        "rfc7643-4.1.2-001",
        "rfc7643-4.1.2-002",
        "rfc7643-4.1.2-003",
        "rfc7643-4.1.2-004",
        "rfc7643-4.1.2-005",
        "rfc7643-4.1.2-006",
        "rfc7643-4.1.2-007",
        "rfc7643-4.1.2-008",
        "rfc7643-4.2-001",
        "rfc7643-4.2-002",
        "rfc7643-4.2-003",
        "rfc7643-4.2-004",
        "rfc7643-4.3-001",
        "rfc7643-4.3-002",
        "rfc7643-4.3-003",
        "rfc7643-4.3-004",
        "rfc7643-5-001",
        "rfc7643-5-002",
        "rfc7643-5-003",
        "rfc7643-5-004",
        "rfc7643-6-001",
        "rfc7643-6-002",
        "rfc7643-6-003",
        "rfc7643-6-004",
        "rfc7643-7-001",
        "rfc7643-7-002",
        "rfc7643-7-003",
        "rfc7643-7-004",
        "rfc7643-7-005",
        "rfc7643-7-006",
        "rfc7643-7-007",
        "rfc7643-7-008",
        "rfc7643-7-009",
        "rfc7643-7-010",
        "rfc7643-7-011",
        "rfc7643-7-012",
        "rfc7643-7-013",
        "rfc7643-7-014",
        "rfc7643-7-015",
        "rfc7643-8-001",
        "rfc7643-8-002",
        "rfc7643-8-003",
        "rfc7643-8-004",
        "rfc7643-9.1-001",
        "rfc7643-9.1-002",
        "rfc7643-9.2-001",
        "rfc7643-9.2-002",
        "rfc7643-9.2-003",
        "rfc7643-9.3-001",
        "rfc7643-9.3-002",
        "rfc7643-10.2.1-001",
        "rfc7643-10.2.1-002",
        "rfc7643-10.3.1-001",
        "rfc7643-10.3.1-002",
        "rfc7643-10.4-001",
        "rfc7643-11.1-001",
        "rfc7643-11.1-002",
    }
)

# Per-RFC expected inventories are data, not procedural completion claims.
# Add another catalog when a source audit reaches the same S00 baseline.
RFC_EXPECTED_INVENTORIES = {
    7643: {
        "sources": RFC7643_SOURCE_CONTRACTS,
        "present_card_contracts": RFC7643_PRESENT_CARD_CONTRACTS,
        "completion_requirement_ids": RFC7643_COMPLETION_REQUIREMENT_IDS,
    }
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


def validate_expected_inventory(
    path: Path,
    rfc: int,
    manifest: list[SourceManifestEntry],
    cards: list[RequirementCard],
) -> list[str]:
    """Reconcile a tracked record with its frozen, per-RFC S00 catalog."""

    expected = RFC_EXPECTED_INVENTORIES.get(rfc)
    if expected is None:
        return []

    errors: list[str] = []
    by_source_id = {entry.identifier: entry for entry in manifest}
    for identifier, contract in expected["sources"].items():
        entry = by_source_id.get(identifier)
        if entry is None:
            errors.append(
                f"{path}: RFC {rfc} expected source ID is missing: "
                f"{identifier} (Locator {contract['Locator']!r})"
            )
            continue
        for field, expected_value in contract.items():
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
    for identifier, contract in expected["present_card_contracts"].items():
        card = by_card_id.get(identifier)
        if card is None:
            errors.append(
                f"{path}: RFC {rfc} expected present requirement ID is "
                f"missing: {identifier}"
            )
            continue
        label = f"{path}: RFC {rfc} requirement contract {identifier}"
        for field in ("Source", "Original keyword", "Canonical level"):
            expected_value = contract[field]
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
        expected_categories = contract["Requirement categories"]
        if actual_categories != expected_categories:
            errors.append(
                f"{label} field Requirement categories must be exactly "
                f"{sorted(expected_categories)!r}, found "
                f"{sorted(actual_categories)!r}"
            )
        expected_relationships = contract.get("Cross-RFC relationships")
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
                eid = erratum_id_from_locator(strip_code(locator))
                status = strip_code(entry.fields.get("Upstream status", "")).lower()
                if eid in RFC_ERRATA[rfc] and status != "unassessed":
                    expected = RFC_ERRATA_STATUS[rfc][eid]
                    if status != expected:
                        errors.append(f"{path}: EID {eid} has status {expected}, found {status}")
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
        errors.extend(validate_expected_inventory(path, rfc, manifest, cards))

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
            expected_inventory = RFC_EXPECTED_INVENTORIES.get(rfc)
            if expected_inventory is not None:
                denominator = expected_inventory["completion_requirement_ids"]
                card_ids = {card.identifier for card in cards}
                errors.extend(
                    validate_completion_requirement_ids(
                        path, rfc, card_ids, denominator
                    )
                )
                contract_ids = frozenset(
                    expected_inventory["present_card_contracts"]
                )
                for identifier in sorted(denominator - contract_ids):
                    errors.append(
                        f"{path}: RFC {rfc} complete normative inventory "
                        f"has no exact semantic contract for denominator "
                        f"requirement ID: {identifier}"
                    )
                for identifier in sorted(contract_ids - denominator):
                    errors.append(
                        f"{path}: RFC {rfc} exact semantic contract is outside "
                        f"the frozen completion denominator: {identifier}"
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
