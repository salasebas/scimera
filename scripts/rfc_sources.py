#!/usr/bin/env python3
"""Derive the offline RFC source catalogs from official RFC Editor files.

The directory must contain `rfcNNNN.txt` and `rfcNNNN.json` for every tracked
RFC, plus `errata.json`. Without `--write`, report each difference from the
checked-in catalogs and exit 1.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import json
from pathlib import Path
import re
import sys

from check_rfc_traceability import (
    KEYWORD_LEVELS,
    RFC_IDS,
    UPSTREAM_LOCAL_TREATMENTS,
    catalog_path,
)


ROOT = Path(__file__).resolve().parents[1]
KEYWORD_RE = re.compile(
    r"\b(?:"
    + "|".join(
        keyword.replace(" ", r"\s+")
        for keyword in sorted(KEYWORD_LEVELS.keys() - {"NONE"}, key=len, reverse=True)
    )
    + r")\b"
)
PAGE_FURNITURE_RE = re.compile(r"\f|.*\[Page \d+\]$|RFC \d+ {3,}.* \d{4}$")
HEADING_RE = re.compile(
    r"(?:(?P<section>\d+(?:\.\d+)*)|(?:Appendix )?(?P<appendix>[A-Z](?:\.\d+)*))\.  \S"
)
BACK_MATTER_RE = re.compile(r"Acknowledge?ments|Contributors|Authors' Addresses")
REFERENCE_RE = re.compile(r" {3}\[([^\]]+)\]")


def parse_text(text: str) -> tuple[dict[str, dict], list[str]]:
    """Return the source parts by URL fragment and the normative reference tags.

    Lines are numbered as in the published file. Front matter and unnumbered
    back matter belong to the document as a whole, so a keyword there is an error.
    """

    lines = [
        "" if PAGE_FURNITURE_RE.match(line) else line.rstrip()
        for line in text.split("\n")
    ]
    parts: dict[str, dict] = {}
    line_parts: list[dict | None] = []
    references: list[str] = []
    current: dict | None = None
    in_references = False
    for number, line in enumerate(lines, start=1):
        heading = HEADING_RE.match(line)
        if heading or BACK_MATTER_RE.fullmatch(line):
            in_references = line.endswith("Normative References")
            current = None
        if heading:
            kind = "section" if heading["section"] else "appendix"
            fragment = f"{kind}-{heading[kind]}"
            if fragment in parts:
                raise ValueError(f"line {number}: duplicate heading {fragment}")
            current = parts[fragment] = {"start": number, "end": number, "keywords": []}
        elif in_references and (reference := REFERENCE_RE.match(line)):
            references.append(reference[1])
        if current is not None and line:
            current["end"] = number
        line_parts.append(current)

    body = "\n".join(lines)
    for match in KEYWORD_RE.finditer(body):
        number = body.count("\n", 0, match.start()) + 1
        part = line_parts[number - 1]
        if part is None:
            raise ValueError(f"line {number}: keyword outside a numbered part")
        part["keywords"].append([number, " ".join(match[0].split())])
    return parts, references


def errata_statuses(rows: list[dict[str, str]], rfc: int) -> dict[str, str]:
    statuses: dict[str, str] = {}
    for row in rows:
        if row["doc-id"] != f"RFC{rfc}":
            continue
        eid = row["errata_id"]
        status = row["errata_status_code"].lower().replace(" ", "-")
        if eid in statuses:
            raise ValueError(f"duplicate RFC{rfc} EID {eid}")
        if status not in UPSTREAM_LOCAL_TREATMENTS:
            raise ValueError(f"RFC{rfc} EID {eid} has unknown status {status!r}")
        statuses[eid] = status
    return dict(sorted(statuses.items(), key=lambda item: int(item[0])))


def build_catalog(directory: Path, rfc: int, errata: list[dict[str, str]]) -> dict:
    text = (directory / f"rfc{rfc}.txt").read_bytes()
    index = json.loads((directory / f"rfc{rfc}.json").read_text(encoding="utf-8"))
    if index["doc_id"] != f"RFC{rfc}":
        raise ValueError(f"rfc{rfc}.json describes {index['doc_id']}")
    parts, references = parse_text(text.decode("utf-8-sig"))
    return {
        "rfc": rfc,
        "text_sha256": hashlib.sha256(text).hexdigest(),
        "updated_by": [int(item.removeprefix("RFC")) for item in index["updated_by"]],
        "normative_references": references,
        "errata": errata_statuses(errata, rfc),
        "parts": parts,
    }


def render(catalog: dict) -> str:
    """Write one source part or erratum per line so that changes diff clearly."""

    fields = []
    for name, value in catalog.items():
        if isinstance(value, dict) and value:
            items = ",\n".join(
                f"    {json.dumps(key)}: {json.dumps(item)}"
                for key, item in value.items()
            )
            fields.append(f"  {json.dumps(name)}: {{\n{items}\n  }}")
        else:
            fields.append(f"  {json.dumps(name)}: {json.dumps(value)}")
    return "{\n" + ",\n".join(fields) + "\n}\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--write", action="store_true", help="update the catalogs")
    args = parser.parse_args(argv)
    try:
        errata = json.loads((args.directory / "errata.json").read_text(encoding="utf-8"))
        catalogs = {rfc: build_catalog(args.directory, rfc, errata) for rfc in RFC_IDS}
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        parser.error(f"invalid RFC Editor files: {error!r}")

    differences: list[str] = []
    for rfc, catalog in catalogs.items():
        path = catalog_path(args.root, rfc)
        rendered = render(catalog)
        if args.write:
            path.parent.mkdir(exist_ok=True)
            path.write_text(rendered, encoding="utf-8")
            continue
        current = path.read_text(encoding="utf-8") if path.is_file() else ""
        differences.extend(
            difflib.unified_diff(
                current.splitlines(),
                rendered.splitlines(),
                f"catalog/{path.name}",
                f"official/{path.name}",
                n=0,
                lineterm="",
            )
        )
    if differences:
        print("\n".join(differences), file=sys.stderr)
        return 1
    print("Wrote the catalogs." if args.write else "The catalogs match the official files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
