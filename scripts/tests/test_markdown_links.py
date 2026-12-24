from __future__ import annotations

from pathlib import Path
import re
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[2]
FENCED_CODE = re.compile(r"^```.*?^```", re.MULTILINE | re.DOTALL)
LOCAL_LINK = re.compile(r"\]\((?![a-z]+:|#)([^)#\s]+)")


def broken_links(root: Path, files: list[str]) -> list[str]:
    return [
        f"{name}: {target}"
        for name in files
        for target in LOCAL_LINK.findall(
            FENCED_CODE.sub("", (root / name).read_text(encoding="utf-8"))
        )
        if not (root / name).parent.joinpath(target).exists()
    ]


class MarkdownLinkTests(unittest.TestCase):
    def test_local_links_point_to_existing_files(self):
        files = subprocess.check_output(
            ["git", "ls-files", "*.md"], cwd=ROOT, text=True
        ).splitlines()
        self.assertIn("docs/support-matrix.md", files)
        self.assertEqual(broken_links(ROOT, files), [])


if __name__ == "__main__":
    unittest.main()
