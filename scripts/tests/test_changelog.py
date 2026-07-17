from __future__ import annotations

from collections import defaultdict
from pathlib import Path
import re
import unittest


CHANGELOG = Path(__file__).resolve().parents[2] / "CHANGELOG.md"
RELEASE_HEADING = re.compile(
    r"^## \[(?P<version>[^\]]+)\]"
    r"(?:\([^)]+\))?"
    r" - .+ \(`(?P<package>[^`]+)`\)$"
)


class ChangelogTests(unittest.TestCase):
    def test_release_headings_are_unique_by_package_and_version(self):
        releases: dict[tuple[str, str], list[int]] = defaultdict(list)
        for line_number, line in enumerate(
            CHANGELOG.read_text(encoding="utf-8").splitlines(),
            start=1,
        ):
            match = RELEASE_HEADING.fullmatch(line)
            if match is None:
                continue
            key = (match.group("package"), match.group("version"))
            releases[key].append(line_number)

        duplicates = {
            key: line_numbers
            for key, line_numbers in releases.items()
            if len(line_numbers) > 1
        }
        diagnostic = "; ".join(
            f"{package} {version} at lines "
            + ", ".join(str(line_number) for line_number in line_numbers)
            for (package, version), line_numbers in sorted(duplicates.items())
        )
        self.assertFalse(
            duplicates,
            f"duplicate changelog release headings: {diagnostic}",
        )


if __name__ == "__main__":
    unittest.main()
