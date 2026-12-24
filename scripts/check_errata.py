"""Compare a downloaded RFC Editor export with Scimera's offline catalog."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys

from check_rfc_traceability import RFC_ERRATA_STATUS


def compare_export(rows: list[dict[str, str]]) -> list[str]:
    expected = {
        (f"RFC{rfc}", eid): status
        for rfc, entries in RFC_ERRATA_STATUS.items()
        for eid, status in entries.items()
    }
    documents = {f"RFC{rfc}" for rfc in RFC_ERRATA_STATUS}
    observed = {}
    for row in rows:
        document = row["doc-id"]
        if document not in documents:
            continue
        key = (document, int(row["errata_id"]))
        if key in observed:
            raise ValueError(f"duplicate {document} EID {key[1]}")
        observed[key] = row["errata_status_code"].lower().replace(" ", "-")

    differences = []
    for key in sorted(expected.keys() | observed.keys()):
        before = expected.get(key, "absent")
        after = observed.get(key, "absent")
        if before != after:
            differences.append(f"{key[0]} EID {key[1]}: {before} -> {after}")
    return differences


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    args = parser.parse_args()
    try:
        rows = json.loads(args.export.read_text(encoding="utf-8"))
        if not isinstance(rows, list):
            raise ValueError("expected a JSON array")
        differences = compare_export(rows)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        parser.error(f"invalid RFC Editor export: {error}")
    if differences:
        print("\n".join(differences), file=sys.stderr)
        return 1
    print("All tracked RFC errata IDs and statuses match the supplied export.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
