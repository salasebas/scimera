#!/usr/bin/env python3
"""Block releases while transitional string-based SCIM errors remain."""

from __future__ import annotations

import re
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
FILES = [ROOT / "README.md"]
for directory in ("src", "tests", "examples", "docs"):
    FILES.extend(path for path in (ROOT / directory).rglob("*") if path.is_file())

LEGACY_CONSTRUCTORS = (
    "invalid_filter",
    "invalid_path",
    "invalid_value",
    "invalid_syntax",
    "mutability",
    "uniqueness",
    "too_many",
    "not_found",
    "conflict",
    "no_target",
    "sensitive",
    "internal",
)
constructor_names = "|".join(map(re.escape, LEGACY_CONSTRUCTORS))
PATTERNS = (
    re.compile(r"\bLegacyError\b"),
    re.compile(r"^\s*detail\s*:\s*String\s*,?\s*$"),
    re.compile(r"\bScimError::new\b"),
    re.compile(rf"\bScimError::(?:{constructor_names})\b"),
)
LEGACY_DECLARATION = re.compile(rf"\bpub\(crate\)\s+fn\s+(?:{constructor_names})\s*[<(]")
STALE_ERROR_API = re.compile(rf"\bfn\s+(?:{constructor_names})\s*[<(]")


def main() -> int:
    matches: list[str] = []
    for path in sorted(FILES):
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except (UnicodeDecodeError, OSError):
            continue
        for line_number, line in enumerate(lines, start=1):
            relative = path.relative_to(ROOT)
            is_stale_error_inventory = relative == Path("docs/architecture/public-api/error.md")
            if (
                any(pattern.search(line) for pattern in PATTERNS)
                or LEGACY_DECLARATION.search(line)
                or (is_stale_error_inventory and STALE_ERROR_API.search(line))
            ):
                matches.append(f"{relative}:{line_number}: {line.strip()}")

    if matches:
        print("typed error API migration is incomplete:")
        print("\n".join(matches))
        return 1

    print("typed error API migration is complete")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
