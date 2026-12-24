#!/usr/bin/env python3
"""Validate the checked-in SCIM RFC traceability records.

The checker compares each record with the official source catalog, its evidence
files, and, once closed, the audited commit. It cannot determine semantic RFC
conformance; that requires the human review documented in docs/rfcs/README.md.
"""

from __future__ import annotations

import argparse
from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass
from datetime import datetime
import hashlib
import json
import os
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
    "Affected RFCs",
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
    "Normative inventory": {"not-assessed", "candidate", "complete"},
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
OPTIONAL_MANIFEST_FIELDS = ("Excluded keywords", "Excluded candidates")
MANIFEST_KINDS = {
    "document",
    "section",
    "appendix",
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
    "section": frozenset({"base-rfc"}),
    "appendix": frozenset({"base-rfc"}),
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
OPTIONAL_CARD_FIELDS = ("Source lines",)
SIGNED_METADATA = (
    "Affected RFCs",
    "Source manifest",
    "Errata review",
    "Implementation audit",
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
EVIDENCE_FIELDS = {
    "Public API": ("src", "docs/reference/public-api", "docs/guides", "docs/rfcs"),
    "Implementation": ("src", "scripts"),
    "Tests": ("tests", "scripts/tests"),
    "Fixtures": ("fixtures",),
}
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
    label: str


@dataclass(frozen=True)
class Evidence:
    path: Path
    line: int | None


@dataclass(frozen=True)
class Record:
    path: Path
    rfc: int
    metadata: dict[str, str]
    manifest: list[SourceManifestEntry]
    cards: list[RequirementCard]
    catalog: dict
    candidates: dict[str, str]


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
            path,
            title,
            live[heading.end : end],
            CARD_FIELDS + OPTIONAL_CARD_FIELDS,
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
            path,
            title,
            live[heading.end : end],
            MANIFEST_FIELDS + OPTIONAL_MANIFEST_FIELDS,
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


def catalog_path(root: Path, rfc: int) -> Path:
    return root / "docs" / "rfcs" / "sources" / f"rfc{rfc}.json"


def candidates_path(root: Path) -> Path:
    return root / "docs" / "rfcs" / "sources" / "candidates.json"


def candidate_sources(payload: bytes, rfc: int) -> dict[str, str]:
    """Map each duty that the baseline audit found to the section that states it."""

    audit = json.loads(payload).get(str(rfc), {"duties": {}, "other_sections": {}})
    sections = {
        f"rfc{rfc}-{section}-{number:03d}": section
        for section, count in audit["duties"].items()
        for number in range(1, count + 1)
    }
    return {
        identifier: f"https://www.rfc-editor.org/rfc/rfc{rfc}.html#section-{section}"
        for identifier, section in (sections | audit["other_sections"]).items()
    }


def reference_locator(rfc: int, tag: str) -> str:
    """Locate a normative reference by its RFC, or by its entry in the source."""

    match = re.fullmatch(r"RFC(\d{4})", tag)
    if match is not None:
        return f"https://www.rfc-editor.org/rfc/rfc{match[1]}.html"
    return f"https://www.rfc-editor.org/rfc/rfc{rfc}.html#{tag}"


def catalog_sources(catalog: dict) -> set[tuple[str, str]]:
    """Return the kind and locator of every part that an exhaustive manifest contains."""

    rfc = catalog["rfc"]
    document = f"https://www.rfc-editor.org/rfc/rfc{rfc}.html"
    return {
        ("document", document),
        *((part.partition("-")[0], f"{document}#{part}") for part in catalog["parts"]),
        *(
            ("normative-reference", reference_locator(rfc, tag))
            for tag in catalog["normative_references"]
        ),
        *(
            ("update", f"https://www.rfc-editor.org/rfc/rfc{update}.html")
            for update in catalog["updated_by"]
        ),
        *(
            ("erratum", f"https://www.rfc-editor.org/errata/eid{eid}")
            for eid in catalog["errata"]
        ),
    }


def cataloged_locator(entry: SourceManifestEntry) -> str:
    """Return the catalog locator that an entry accounts for.

    References and updates can point at the applicable section of their target.
    """

    locator = normalized_official_locator(entry.fields.get("Locator", ""))
    document, _, _ = locator.partition("#")
    own_document = f"https://www.rfc-editor.org/rfc/rfc{entry.rfc}.html"
    kind = strip_code(entry.fields.get("Kind", "")).lower()
    if kind in {"normative-reference", "update"} and document != own_document:
        return document
    return locator


def source_lines(value: str) -> set[int] | None:
    lines: set[int] = set()
    for item in strip_code(value).split(","):
        match = re.fullmatch(r"L([1-9]\d*)(?:-L([1-9]\d*))?", item.strip())
        if match is None:
            return None
        start, end = int(match[1]), int(match[2] or match[1])
        if end < start:
            return None
        lines.update(range(start, end + 1))
    return lines


def excluded_keyword_lines(entry: SourceManifestEntry) -> dict[str, set[int]] | None:
    """Parse one `Lnn[-Lnn][, ...]: reason` exclusion per physical line."""

    exclusions: dict[str, set[int]] = {}
    for item in entry.fields.get("Excluded keywords", "").splitlines():
        locator, separator, reason = item.partition(":")
        lines = source_lines(locator)
        if not separator or lines is None or not has_concrete_reason(reason):
            return None
        exclusions[locator] = lines
    return exclusions


def excluded_candidates(entry: SourceManifestEntry) -> set[str] | None:
    """Parse one `rfcNNNN-SECTION-NNN: reason` exclusion per physical line."""

    excluded: set[str] = set()
    for item in entry.fields.get("Excluded candidates", "").splitlines():
        identifier, separator, reason = item.partition(":")
        if not separator or not has_concrete_reason(reason):
            return None
        excluded.add(identifier.strip())
    return excluded


def unclaimed_candidates(record: Record) -> list[str]:
    claimed = {card.identifier for card in record.cards}
    for entry in record.manifest:
        claimed |= excluded_candidates(entry) or set()
    return sorted(record.candidates.keys() - claimed)


def unclaimed_keywords(record: Record) -> dict[str, list[str]]:
    """Return the BCP 14 keywords per source part that no decision covers.

    A repeated keyword on one line needs one card per occurrence.
    """

    claims: Counter[tuple[int, str]] = Counter()
    for card in record.cards:
        keyword = strip_code(card.fields.get("Original keyword", "")).upper()
        for line in source_lines(card.fields.get("Source lines", "")) or ():
            claims[line, keyword] += 1
    excluded = {
        line
        for entry in record.manifest
        for lines in (excluded_keyword_lines(entry) or {}).values()
        for line in lines
    }
    unclaimed: dict[str, list[str]] = {}
    for part, details in record.catalog["parts"].items():
        occurrences = Counter((line, word) for line, word in details["keywords"])
        for (line, word), count in occurrences.items():
            if line not in excluded and claims[line, word] < count:
                unclaimed.setdefault(part, []).append(f"L{line} {word}")
    return unclaimed


def parse_record(
    rfc: int, path: Path, text: str, catalog: dict, candidates: dict[str, str]
) -> tuple[Record, list[str]]:
    cards, errors = requirement_cards(path, text)
    manifest, manifest_errors = source_manifest_entries(path, text)
    record = Record(path, rfc, metadata_for(text), manifest, cards, catalog, candidates)
    return record, errors + manifest_errors


def audit_content(root: Path, rfc: int, read: Callable[[str], bytes]) -> dict:
    """Collect everything a reviewer signs, read from one version of the tree."""

    path = root / "docs" / "rfcs" / f"rfc{rfc}.md"
    text = read(path.relative_to(root).as_posix()).decode("utf-8")
    catalog = json.loads(read(catalog_path(root, rfc).relative_to(root).as_posix()))
    candidates = read(candidates_path(root).relative_to(root).as_posix())
    record, _ = parse_record(rfc, path, text, catalog, candidate_sources(candidates, rfc))
    evidence = {
        link.path.relative_to(root).as_posix()
        for card in record.cards
        if strip_code(card.fields.get("Evidence status", "")).lower() == "active"
        for field in EVIDENCE_FIELDS
        for link in local_links(path, card.fields.get(field, ""))
    }
    return {
        "metadata": {field: record.metadata.get(field) for field in SIGNED_METADATA},
        "catalog": catalog,
        "candidates": json.loads(candidates).get(str(rfc)),
        "cards": {card.identifier: card.fields for card in record.cards},
        "manifest": {entry.identifier: entry.fields for entry in record.manifest},
        "evidence": {
            name: hashlib.sha256(read(name)).hexdigest() for name in evidence
        },
    }


def content_digest(content: dict, commit: str, reviewer: str, reviewed_at: str) -> str:
    """Bind the reviewed content to its commit and to who reviewed it, and when."""

    signature = {
        "commit": commit,
        "content": content,
        "reviewed_at": reviewed_at,
        "reviewer": reviewer,
    }
    serialized = json.dumps(
        signature, ensure_ascii=False, separators=(",", ":"), sort_keys=True
    )
    return hashlib.sha256(
        f"scimera-rfc-audit-v2\n{serialized}".encode("utf-8")
    ).hexdigest()


def changed_content(audited: dict, current: dict) -> list[str]:
    changes = []
    for name in ("metadata", "cards", "manifest", "evidence"):
        before, after = audited[name], current[name]
        changes.extend(
            key
            for key in sorted(before.keys() | after.keys())
            if before.get(key) != after.get(key)
        )
    changes.extend(
        name
        for name in ("catalog", "candidates")
        if audited[name] != current[name]
    )
    return changes


def git(root: Path, *args: str) -> subprocess.CompletedProcess[bytes]:
    """Run Git on the objects of this repository, ignoring local overrides."""

    return subprocess.run(
        ["git", "--no-replace-objects", "-C", str(root), *args],
        capture_output=True,
        env={k: v for k, v in os.environ.items() if not k.startswith("GIT_")},
    )


def worktree_reader(root: Path) -> Callable[[str], bytes]:
    return lambda name: (root / name).read_bytes()


def commit_reader(root: Path, commit: str) -> Callable[[str], bytes]:
    def read(name: str) -> bytes:
        result = git(root, "cat-file", "blob", f"{commit}:{name}")
        if result.returncode:
            raise FileNotFoundError(f"{name} is not a file in commit {commit}")
        return result.stdout

    return read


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
        if re.fullmatch(re.escape(document) + r"#[A-Za-z0-9-]+", normalized):
            return True
        return re.fullmatch(
            r"https://www\.rfc-editor\.org/rfc/rfc\d{4}\.html"
            r"(?:#(?:name-[a-z0-9.-]+|section-[A-Za-z0-9.]+|appendix-[A-Za-z0-9.]+))?",
            normalized,
        ) is not None
    return False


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


def _link_payload_end(text: str, start: int) -> int | None:
    """Return the index of the parenthesis that closes a link destination."""

    depth = 0
    for index in range(start, len(text)):
        if text[index] not in "()" or _is_escaped(text, index):
            continue
        if text[index] == "(":
            depth += 1
        elif depth == 0:
            return index
        else:
            depth -= 1
    return None


def markdown_links(text: str) -> list[tuple[str, str]]:
    """Extract live inline-link labels and destinations without a dependency.

    As in CommonMark, a link cannot contain another link, so the inner one wins.
    An image can be part of a link label.
    """

    visible = _mask_inline_code(live_markdown_text(text))
    links: list[tuple[str, str]] = []
    openers: list[int] = []
    index = 0
    while index < len(visible):
        char = visible[index]
        if char not in "[]" or _is_escaped(visible, index):
            index += 1
            continue
        if char == "[":
            openers.append(index)
            index += 1
            continue
        opener = openers.pop() if openers else None
        index += 1
        if opener is None or not visible.startswith("(", index):
            continue
        end = _link_payload_end(visible, index + 1)
        if end is None:
            continue
        destination = _link_destination(visible[index + 1 : end])
        if destination is None:
            continue
        links.append((text[opener + 1 : index - 1], destination))
        is_image = opener > 0 and visible[opener - 1] == "!"
        if not is_image or _is_escaped(visible, opener - 1):
            openers.clear()
        index = end + 1
    return links


def _local_link_parts(raw: str) -> tuple[str, str]:
    path_text, separator, fragment = raw.partition("#")
    return unquote(path_text), unquote(fragment) if separator else ""


def local_link_targets(source: Path, text: str) -> list[Path]:
    targets: list[Path] = []
    for _, raw in markdown_links(text):
        target, _ = _local_link_parts(raw)
        if not target or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
            continue
        targets.append((source.parent / target).resolve())
    return targets


def local_links(source: Path, text: str) -> list[LocalLink]:
    links: list[LocalLink] = []
    for label, raw in markdown_links(text):
        path_text, fragment = _local_link_parts(raw)
        if not path_text or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", path_text):
            continue
        links.append(
            LocalLink(
                path=Path(os.path.normpath(source.parent / path_text)),
                fragment=fragment,
                label=label,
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


def anchor_line(link: LocalLink) -> tuple[int | None, str | None]:
    """Find the one line that the backticked anchor in an evidence label quotes."""

    if link.fragment:
        return None, "must quote its target in backticks instead of using a line locator"
    if not link.path.is_file():
        return None, "target must be an existing file, not a directory"
    anchors = re.findall(r"`([^`]+)`", link.label)
    if len(anchors) != 1:
        return None, "label must contain exactly one backticked anchor"
    content = link.path.read_bytes()
    anchor = anchors[0].encode("utf-8")
    count = content.count(anchor)
    if count != 1:
        return None, f"anchor {anchors[0]!r} occurs {count} times in {link.path.name}"
    return content.count(b"\n", 0, content.index(anchor)) + 1, None


def validate_evidence_value(
    card: RequirementCard,
    field: str,
    allowed_directories: tuple[Path, ...],
    require_exact: bool,
) -> tuple[list[Evidence], list[str]]:
    value = card.fields[field]
    label = f"{card.source_file}: {card.identifier}"
    if is_structured_none(value):
        if local_links(card.source_file, value):
            return [], [f"{label}: {field} none value must not link evidence"]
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

    valid_links: list[Evidence] = []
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
        if link.path.resolve() != link.path:
            errors.append(f"{label}: {field} link target must not use a symlink: {link.path}")
            continue
        line = None
        if require_exact:
            line, anchor_error = anchor_line(link)
            if anchor_error is not None:
                errors.append(f"{label}: active {field} evidence {anchor_error}")
                continue
        elif not link.path.is_file():
            errors.append(
                f"{label}: {field} link target must be a file, not a directory: {link.path}"
            )
            continue
        valid_links.append(Evidence(link.path, line))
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


def test_anchor_consumes_fixture(test: Evidence, fixture: Evidence) -> bool:
    try:
        text = test.path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return False
    tokens, valid = rust_tokens(text)
    if not valid:
        return False
    for index, token in enumerate(tokens):
        if (
            token.kind != "identifier"
            or token.value not in {"include_str", "include_bytes"}
            or token.line != test.line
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
    validated_evidence: dict[str, list[Evidence]] = {}
    for field, directories in EVIDENCE_FIELDS.items():
        paths, evidence_errors = validate_evidence_value(
            card,
            field,
            tuple(root / directory for directory in directories),
            require_exact,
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
                test_anchor_consumes_fixture(test, fixture)
                for test in validated_evidence["Tests"]
            ):
                errors.append(
                    f"{label}: active Tests evidence does not consume fixture {fixture.path.relative_to(root)} at an exact Tests anchor"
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


def expected_overall_coverage(cards: list[RequirementCard]) -> str:
    applicable = {
        strip_code(card.fields.get("Coverage", "")).lower() for card in cards
    } - {"not-applicable"}
    if applicable <= {"complete"}:
        return "complete"
    return "missing" if applicable == {"missing"} else "partial"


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


def unknown_tracked_part(locator: str, catalogs: dict[int, dict]) -> bool:
    """Report whether a locator names a missing part of an RFC that has a catalog."""

    match = re.fullmatch(
        r"https://www\.rfc-editor\.org/rfc/rfc(\d{4})\.html#((?:section|appendix)-.+)",
        locator,
    )
    if match is None or int(match[1]) not in catalogs:
        return False
    return match[2] not in catalogs[int(match[1])]["parts"]


def validate_sources(record: Record, catalogs: dict[int, dict]) -> list[str]:
    """Reject manifest entries and line citations that the source contradicts."""

    errors: list[str] = []
    parts = record.catalog["parts"]
    errata = record.catalog["errata"]
    sources = catalog_sources(record.catalog)
    recorded_errata: set[str] = set()
    claimed: dict[int, str] = {}
    card_ids = {card.identifier for card in record.cards}

    for card in record.cards:
        label = f"{record.path}: {card.identifier}"
        for target in re.findall(
            r"https://[^\s;]+", card.fields.get("Cross-RFC relationships", "")
        ):
            if unknown_tracked_part(target, catalogs):
                errors.append(f"{label}: {target} is not a cataloged part of its RFC")
        source = normalized_official_locator(card.fields.get("Source", ""))
        audited_source = record.candidates.get(card.identifier, source)
        if source != audited_source:
            errors.append(f"{label}: the audited candidate with this ID is at {audited_source}")
        value = card.fields.get("Source lines")
        part = parts.get(strip_code(card.fields.get("Source", "")).partition("#")[2])
        if part is None:
            errors.append(f"{label}: Source is not a cataloged part of RFC {record.rfc}")
            continue
        if value is None:
            continue
        lines = source_lines(value)
        if lines is None:
            errors.append(f"{label}: Source lines must use 'L10' or 'L10-L12', comma-separated")
            continue
        if min(lines) < part["start"] or max(lines) > part["end"]:
            errors.append(
                f"{label}: Source lines must stay within L{part['start']}-L{part['end']}"
            )
        keyword = strip_code(card.fields.get("Original keyword", "")).upper()
        cited = {line for line, word in part["keywords"] if word == keyword} & lines
        if keyword != "NONE" and not cited:
            errors.append(f"{label}: no cited Source line contains the keyword {keyword}")
        claimed.update((line, card.identifier) for line in cited)

    for entry in record.manifest:
        label = f"{record.path}: {entry.identifier}"
        kind = strip_code(entry.fields.get("Kind", "")).lower()
        locator = cataloged_locator(entry)
        if kind == "erratum":
            eid = locator.rpartition("/eid")[2]
            recorded_errata.add(eid)
            status = strip_code(entry.fields.get("Upstream status", "")).lower()
            if eid not in errata:
                errors.append(
                    f"{label}: erratum EID {eid} is not cataloged for RFC {record.rfc}"
                )
            elif status != errata[eid]:
                errors.append(f"{label}: EID {eid} has status {errata[eid]}, found {status}")
        elif kind in {"section", "appendix", "update"} and (kind, locator) not in sources:
            errors.append(f"{label}: {locator} is not a cataloged {kind} of RFC {record.rfc}")

        target = normalized_official_locator(entry.fields.get("Locator", ""))
        if kind in {"normative-reference", "update"} and unknown_tracked_part(target, catalogs):
            errors.append(f"{label}: {target} is not a cataloged part of its RFC")

        excluded = excluded_candidates(entry)
        if excluded is None:
            errors.append(
                f"{label}: each Excluded candidates line must use 'rfcNNNN-SECTION-NNN: reason'"
            )
        for identifier in sorted(excluded or set()):
            if record.candidates.get(identifier) != target:
                errors.append(f"{label}: {identifier} is not an audited candidate of {target}")
        for identifier in sorted((excluded or set()) & card_ids):
            errors.append(f"{label}: candidate {identifier} is excluded but has a card")

        if "Excluded keywords" not in entry.fields:
            continue
        exclusions = excluded_keyword_lines(entry)
        if exclusions is None:
            errors.append(f"{label}: each Excluded keywords line must use 'L10-L12: reason'")
            continue
        part = parts.get(locator.partition("#")[2])
        if part is None or kind not in {"section", "appendix"}:
            errors.append(f"{label}: only a cataloged section or appendix can exclude keywords")
            continue
        keyword_lines = {line for line, _ in part["keywords"]}
        for text, lines in exclusions.items():
            if min(lines) < part["start"] or max(lines) > part["end"]:
                errors.append(
                    f"{label}: Excluded keywords must stay within L{part['start']}-L{part['end']}"
                )
            if not lines & keyword_lines:
                errors.append(f"{label}: Excluded keywords {text} contains no keyword")
            for line in sorted(lines & claimed.keys()):
                errors.append(f"{label}: L{line} is excluded but claimed by {claimed[line]}")

    for eid in sorted(errata.keys() - recorded_errata, key=int):
        errors.append(f"{record.path}: missing source-manifest entry for EID {eid}")
    return errors


def missing_sources(record: Record) -> list[str]:
    recorded = {
        (strip_code(entry.fields.get("Kind", "")).lower(), cataloged_locator(entry))
        for entry in record.manifest
    }
    return [
        f"{record.path}: the source manifest has no {kind} entry for {locator}"
        for kind, locator in sorted(catalog_sources(record.catalog) - recorded)
    ]


def required_affected_rfcs(record: Record) -> set[int]:
    """Return the tracked RFCs that the source or a card already ties to it."""

    related = {
        int(target)
        for card in record.cards
        for target in re.findall(
            r"\|\s*RFC (\d{4})\s*\|", card.fields.get("Cross-RFC relationships", "")
        )
    }
    incorporated = catalog_sources(record.catalog) | {
        (strip_code(entry.fields.get("Kind", "")).lower(), cataloged_locator(entry))
        for entry in record.manifest
    }
    related.update(
        int(match[1])
        for kind, locator in incorporated
        if kind == "normative-reference"
        and (match := re.search(r"/rfc(\d{4})\.html$", locator))
    )
    return {record.rfc, *record.catalog["updated_by"], *(related & set(RFC_IDS))}


def closure_gaps(record: Record) -> list[str]:
    """List what a record still needs before a reviewer can sign it."""

    path, metadata = record.path, record.metadata
    errors = missing_sources(record)
    for part, keywords in unclaimed_keywords(record).items():
        errors.append(
            f"{path}: {part} has keywords without a card or exclusion: "
            f"{', '.join(keywords)}"
        )
    if unclaimed := unclaimed_candidates(record):
        errors.append(
            f"{path}: audited candidates without a card or exclusion: {', '.join(unclaimed)}"
        )
    for card in record.cards:
        if "Source lines" not in card.fields:
            errors.append(f"{path}: {card.identifier}: missing Source lines")
    for entry in record.manifest:
        if strip_code(entry.fields.get("Assessment", "")).lower() != "reviewed":
            errors.append(f"{path}: {entry.identifier}: Assessment is not reviewed")

    inventory_locators = {
        normalized_official_locator(entry.fields.get("Locator", ""))
        for entry in record.manifest
        if strip_code(entry.fields.get("Disposition", "")).lower() == "inventory"
    }
    card_locators = {
        normalized_official_locator(card.fields.get("Source", ""))
        for card in record.cards
    }
    for locator in sorted(card_locators - inventory_locators):
        errors.append(f"{path}: {locator} has cards but is not dispositioned as inventory")
    for locator in sorted(inventory_locators - card_locators):
        errors.append(f"{path}: {locator} is dispositioned as inventory but has no cards")

    affected = {
        int(rfc) for rfc in re.findall(r"RFC (\d{4})", metadata.get("Affected RFCs", ""))
    }
    for rfc in sorted(required_affected_rfcs(record) - affected):
        errors.append(f"{path}: Affected RFCs must include RFC {rfc}")
    for rfc in sorted(affected - set(RFC_IDS)):
        errors.append(f"{path}: affected RFC {rfc} has no traceability record")

    if expected_coverage_percentage(record.cards) == "unavailable":
        errors.append(f"{path}: a complete inventory needs a requirement that applies here")
    for field, expected in (
        ("Source manifest", "exhaustive"),
        ("Errata review", "complete"),
        ("Implementation audit", "complete"),
    ):
        if metadata.get(field) != expected:
            errors.append(f"{path}: a complete inventory requires {field}: {expected}")
    return errors


def signature_errors(record: Record, root: Path) -> list[str]:
    """Check that a closed record still matches what its reviewer signed."""

    path, metadata = record.path, record.metadata
    errors: list[str] = []
    for field, expected in (
        ("Independent review", "complete"),
        ("Overall coverage", expected_overall_coverage(record.cards)),
        ("Requirement count", str(len(record.cards))),
        ("Coverage percentage", expected_coverage_percentage(record.cards)),
    ):
        if metadata.get(field) != expected:
            errors.append(f"{path}: a complete inventory requires {field}: {expected}")

    reviewer = metadata.get("Reviewer", "").strip()
    if reviewer.lower() in PLACEHOLDER_REVIEW_VALUES or len(reviewer) < 3:
        errors.append(f"{path}: Reviewer must identify the person who signed the review")
    reviewed_at = metadata.get("Reviewed at", "")
    try:
        datetime.strptime(reviewed_at, "%Y-%m-%dT%H:%M:%SZ")
        valid_timestamp = len(reviewed_at) == len("2026-07-16T12:00:00Z")
    except ValueError:
        valid_timestamp = False
    if not valid_timestamp:
        errors.append(
            f"{path}: Reviewed at must be a UTC timestamp like 2026-07-16T12:00:00Z"
        )

    commit = metadata.get("Audited implementation commit", "")
    if re.fullmatch(r"[0-9a-f]{40}", commit) is None:
        errors.append(f"{path}: a complete inventory requires the full audited commit SHA")
        return errors
    if git(root, "merge-base", "--is-ancestor", commit, "HEAD").returncode:
        errors.append(
            f"{path}: audited commit {commit} is not in the history of HEAD; "
            "a shallow clone needs the full history"
        )
        return errors
    try:
        audited = audit_content(root, record.rfc, commit_reader(root, commit))
        current = audit_content(root, record.rfc, worktree_reader(root))
    except (OSError, ValueError) as error:
        errors.append(f"{path}: cannot read the audited content: {error}")
        return errors
    if metadata.get("Content digest") != content_digest(audited, commit, reviewer, reviewed_at):
        errors.append(
            f"{path}: Content digest does not match the reviewer, the timestamp, "
            f"and the content of audited commit {commit}"
        )
    changes = changed_content(audited, current)
    if changes:
        errors.append(
            f"{path}: changed since audited commit {commit}: {', '.join(changes)}; "
            "reopen the record and review it again"
        )
    return errors


def validate_stage(record: Record, root: Path) -> list[str]:
    path, metadata = record.path, record.metadata
    errors: list[str] = []
    for entry in record.manifest:
        reviewed = strip_code(entry.fields.get("Assessment", "")).lower() == "reviewed"
        pending = strip_code(entry.fields.get("Disposition", "")).lower() == "pending"
        if reviewed and pending:
            errors.append(
                f"{path}: {entry.identifier}: reviewed Assessment requires a terminal Disposition"
            )
        elif not reviewed and not pending:
            errors.append(
                f"{path}: {entry.identifier}: only a reviewed Assessment can have a terminal Disposition"
            )

    if metadata.get("Source manifest") == "exhaustive":
        errors.extend(missing_sources(record))
    if metadata.get("Errata review") == "complete":
        errors.extend(
            f"{path}: {entry.identifier}: complete Errata review requires a reviewed Assessment"
            for entry in record.manifest
            if strip_code(entry.fields.get("Kind", "")).lower() == "erratum"
            and strip_code(entry.fields.get("Assessment", "")).lower() != "reviewed"
        )

    inventory = metadata.get("Normative inventory")
    if inventory == "complete":
        return list(
            dict.fromkeys(
                errors + closure_gaps(record) + signature_errors(record, root)
            )
        )

    if inventory == "not-assessed":
        if record.cards:
            errors.append(
                f"{path}: not-assessed inventory must not contain requirement "
                "cards; promote it to candidate before adding the first card"
            )
        if metadata.get("Source manifest") != "non-exhaustive":
            errors.append(
                f"{path}: not-assessed inventory requires Source manifest: non-exhaustive"
            )
        if any(
            strip_code(entry.fields.get("Assessment", "")).lower() != "unassessed"
            for entry in record.manifest
        ):
            errors.append(
                f"{path}: not-assessed inventory requires every manifest Assessment to be unassessed"
            )
    for field in (
        "Reviewer",
        "Reviewed at",
        "Content digest",
        "Requirement count",
        "Coverage percentage",
    ):
        if metadata.get(field) != "unavailable":
            errors.append(f"{path}: {field} must be 'unavailable' until the inventory is complete")
    for field in ("Independent review", "Overall coverage"):
        if metadata.get(field) == "complete":
            errors.append(f"{path}: {field}: complete requires Normative inventory: complete")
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
    catalogs: dict[int, dict] = {}
    for rfc in RFC_IDS:
        try:
            catalogs[rfc] = json.loads(catalog_path(root, rfc).read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            errors.append(f"cannot read the RFC {rfc} source catalog: {error}")
    try:
        candidates = {rfc: candidate_sources(candidates_path(root).read_bytes(), rfc) for rfc in RFC_IDS}
    except (OSError, ValueError, KeyError) as error:
        return [*errors, f"cannot read the audited candidates: {error}"]

    for rfc in RFC_IDS:
        path = rfc_dir / f"rfc{rfc}.md"
        if not path.is_file() or rfc not in catalogs:
            continue
        text = path.read_text(encoding="utf-8")
        entries = metadata_entries(text)
        record, parse_errors = parse_record(rfc, path, text, catalogs[rfc], candidates[rfc])
        metadata, manifest, cards = record.metadata, record.manifest, record.cards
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

        affected = metadata.get("Affected RFCs", "unavailable")
        if (
            affected != "unavailable"
            and re.fullmatch(r"RFC \d{4}(?:, RFC \d{4})*", affected) is None
        ):
            errors.append(
                f"{path}: Affected RFCs must be 'unavailable' or a list like 'RFC 7643, RFC 7644'"
            )

        errors.extend(parse_errors)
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
        errors.extend(validate_sources(record, catalogs))
        errors.extend(validate_stage(record, root))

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
    report = parser.add_mutually_exclusive_group()
    report.add_argument(
        "--gaps",
        type=int,
        choices=RFC_IDS,
        help="list what this RFC record needs before a reviewer can sign it",
    )
    report.add_argument(
        "--digest",
        type=int,
        choices=RFC_IDS,
        help="print the content digest that signs this RFC record at HEAD",
    )
    parser.add_argument("--reviewer", help="person who signs, required with --digest")
    parser.add_argument("--reviewed-at", help="UTC timestamp, required with --digest")
    args = parser.parse_args(argv)
    if args.digest and not (args.reviewer and args.reviewed_at):
        parser.error("--digest requires --reviewer and --reviewed-at")
    return args


def report_gaps(root: Path, rfc: int) -> int:
    path = root / "docs" / "rfcs" / f"rfc{rfc}.md"
    catalog = json.loads(catalog_path(root, rfc).read_text(encoding="utf-8"))
    candidates = candidate_sources(candidates_path(root).read_bytes(), rfc)
    record, _ = parse_record(rfc, path, path.read_text(encoding="utf-8"), catalog, candidates)
    gaps = closure_gaps(record)
    print("\n".join(gaps) or "No machine-checkable gap. The human review remains.")
    return 1 if gaps else 0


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
    if args.gaps:
        return report_gaps(root, args.gaps)
    if args.digest:
        if report_gaps(root, args.digest):
            return 1
        commit = git(root, "rev-parse", "HEAD").stdout.decode().strip()
        content = audit_content(root, args.digest, commit_reader(root, commit))
        if content != audit_content(root, args.digest, worktree_reader(root)):
            print(f"The working tree differs from {commit}.", file=sys.stderr)
            return 1
        digest = content_digest(content, commit, args.reviewer, args.reviewed_at)
        print(f"Audited implementation commit: {commit}")
        print(f"Content digest: {digest}")
        return 0

    print("RFC traceability structure is valid.")
    print("Structural validation only; semantic RFC conformance still requires human audit.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
