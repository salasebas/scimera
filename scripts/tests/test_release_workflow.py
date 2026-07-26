from __future__ import annotations

from pathlib import Path
import re
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[2]
RELEASE_CONFIG = ROOT / "release-plz.toml"
RELEASE_WORKFLOW = ROOT / ".github" / "workflows" / "release-plz.yml"


def workflow_job(workflow: str, name: str) -> str:
    match = re.search(
        rf"(?ms)^  {re.escape(name)}:\n(?P<body>.*?)(?=^  [a-z][a-z0-9-]*:\n|\Z)",
        workflow,
    )
    if match is None:
        raise AssertionError(f"missing workflow job: {name}")
    return match.group("body")


class ReleaseWorkflowTests(unittest.TestCase):
    def test_release_requires_merging_a_release_pr(self):
        with RELEASE_CONFIG.open("rb") as release_config:
            workspace = tomllib.load(release_config)["workspace"]

        self.assertIs(workspace["release_always"], False)

    def test_release_pr_waits_for_a_successful_release_attempt(self):
        workflow = RELEASE_WORKFLOW.read_text(encoding="utf-8")
        release_pr = workflow_job(workflow, "release-pr")

        self.assertIn("needs: release", release_pr)
        self.assertIn("needs.release.result == 'success'", release_pr)
        self.assertIn("github.event_name == 'workflow_dispatch'", release_pr)
        self.assertIn("always()", release_pr)

    def test_release_workflow_serializes_main_branch_runs(self):
        workflow = RELEASE_WORKFLOW.read_text(encoding="utf-8")
        workflow_prefix = workflow.split("\njobs:\n", maxsplit=1)[0]

        self.assertIn("concurrency:", workflow_prefix)
        self.assertIn("group: release-plz-${{ github.ref }}", workflow_prefix)
        self.assertIn("cancel-in-progress: false", workflow_prefix)


if __name__ == "__main__":
    unittest.main()
