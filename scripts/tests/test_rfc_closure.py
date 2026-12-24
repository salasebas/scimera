from __future__ import annotations

import contextlib
import io
import json
import os
import subprocess
import unittest
from unittest import mock

import test_check_rfc_traceability as support


CHECKER = support.CHECKER
RFC = 7642
DOCUMENT = f"https://www.rfc-editor.org/rfc/rfc{RFC}.html"
REVIEWER = "Alice Reviewer"
REVIEWED_AT = "2026-07-16T12:00:00Z"
CATALOG = {
    "updated_by": [9865],
    "normative_references": ["RFC2119"],
    "errata": {"7696": "verified"},
    "parts": {
        "section-1": {
            "start": 10,
            "end": 20,
            "keywords": [[12, "MUST"], [14, "SHOULD"], [16, "MUST"], [16, "MUST"]],
        },
        "section-2": {"start": 21, "end": 30, "keywords": []},
    },
}


def entry(number: int, kind: str, locator: str, disposition: str) -> str:
    status = {
        "erratum": "verified",
        "normative-reference": "incorporated-normative",
        "update": "standards-track-update",
    }.get(kind, "base-rfc")
    return support.source_entry(
        f"source-rfc{RFC}-{number:03d}",
        kind=kind,
        locator=locator,
        upstream_status=status,
        local_treatment=CHECKER.UPSTREAM_LOCAL_TREATMENTS[status],
        assessment="reviewed",
        disposition=disposition,
    )


SECTION_1 = entry(2, "section", f"{DOCUMENT}#section-1", "inventory").replace(
    "- Notes:", "- Excluded keywords: L14: example text\n- Notes:"
)
SECTION_2 = entry(
    3, "section", f"{DOCUMENT}#section-2", "excluded-informative"
).replace("- Notes:", "- Excluded candidates: rfc7642-2-001: repeats section 1\n- Notes:")
REFERENCE = entry(
    4, "normative-reference", "https://www.rfc-editor.org/rfc/rfc2119.html", "reference"
)
UPDATE = entry(
    5, "update", "https://www.rfc-editor.org/rfc/rfc9865.html#section-4", "reference"
)
ERRATUM = entry(6, "erratum", "https://www.rfc-editor.org/errata/eid7696", "metadata")
CARDS = [
    support.card(
        RFC, f"rfc{RFC}-1-{number:03d}", coverage="complete", source_lines=lines
    )
    for number, lines in enumerate(("L12", "L16", "L16"), start=1)
]


def ready_record() -> str:
    """Return a record whose only missing gate is the human signature."""

    return (
        support.add_manifest_entries(
            support.record(
                RFC,
                inventory="candidate",
                errata="complete",
                implementation_audit="complete",
                affected="RFC 7642, RFC 9865",
                manifest_state="exhaustive",
                manifest_assessment="reviewed",
                manifest_disposition="metadata",
                manifest_upstream_status="base-rfc",
                manifest_local_treatment="base",
            ),
            SECTION_1 + SECTION_2 + REFERENCE + UPDATE + ERRATUM,
        )
        + "".join(CARDS)
    )


class ClosureTests(unittest.TestCase):
    def setUp(self) -> None:
        self.repo = support.RepositoryFixture()
        self.addCleanup(self.repo.close)
        self.root = self.repo.root.resolve()
        self.path = self.root / "docs" / "rfcs" / f"rfc{RFC}.md"
        self.evidence = self.root / "src" / "lib.rs"
        self.git("init", "--quiet")
        self.repo.write_catalog(RFC, **CATALOG)
        self.repo.write_catalog(9865, parts={"section-4": {"start": 1, "end": 2, "keywords": []}})
        self.repo.write_catalog(7644, parts={"section-3": {"start": 1, "end": 2, "keywords": []}})
        self.repo.write_candidates({"1": 3, "2": 1})
        self.repo.write_record(RFC, ready_record())
        self.repo.sync_dashboard()

    def git(self, *args: str) -> str:
        identity = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
        result = subprocess.run(
            ["git", *identity, "-c", "commit.gpgsign=false", *args],
            cwd=self.root,
            capture_output=True,
            text=True,
            check=True,
        )
        return result.stdout.strip()

    def commit(self) -> str:
        self.git("add", "--all")
        self.git("commit", "--quiet", "--allow-empty", "--message", "content")
        return self.git("rev-parse", "HEAD")

    def digest(self, commit: str) -> str:
        read = CHECKER.commit_reader(self.root, commit)
        content = CHECKER.audit_content(self.root, RFC, read)
        return CHECKER.content_digest(content, commit, REVIEWER, REVIEWED_AT)

    def replace(self, old: str, new: str) -> None:
        text = self.path.read_text(encoding="utf-8")
        self.assertIn(old, text)
        self.path.write_text(text.replace(old, new), encoding="utf-8")

    def set_metadata(self, **fields: str) -> None:
        text = self.path.read_text(encoding="utf-8")
        metadata = CHECKER.metadata_for(text)
        for name, value in fields.items():
            field = name.replace("_", " ").replace("rfcs", "RFCs")
            text = text.replace(f"- {field}: `{metadata[field]}`", f"- {field}: `{value}`")
        self.path.write_text(text, encoding="utf-8")
        self.repo.sync_dashboard()

    def sign(self, commit: str) -> None:
        self.set_metadata(
            Normative_inventory="complete",
            Independent_review="complete",
            Reviewer=REVIEWER,
            Reviewed_at=REVIEWED_AT,
            Content_digest=self.digest(commit),
            Audited_implementation_commit=commit,
            Overall_coverage="complete",
            Requirement_count="3",
            Coverage_percentage="100.0%",
        )

    def close_record(self) -> str:
        commit = self.commit()
        self.sign(commit)
        self.assertEqual(self.repo.errors(), [])
        self.commit()
        return commit

    def assert_error_contains(self, needle: str) -> None:
        errors = self.repo.errors()
        self.assertTrue(any(needle in error for error in errors), (needle, errors))

    def test_record_closes_and_reopens_by_reverting_the_signature(self):
        self.assertEqual(self.repo.errors(), [])
        self.close_record()
        self.assertEqual(self.repo.errors(), [])

        self.evidence.write_text("// code\n// changed\n", encoding="utf-8")
        self.assert_error_contains("changed since audited commit")
        self.git("revert", "--no-commit", "HEAD")
        self.assertEqual(self.repo.errors(), [])

    def test_complete_inventory_needs_every_source_part(self):
        self.close_record()
        cases = (
            (SECTION_2, "", f"no section entry for {DOCUMENT}#section-2"),
            (REFERENCE, "", "no normative-reference entry for https://www.rfc-editor.org/rfc/rfc2119.html"),
            (UPDATE, "", "no update entry for https://www.rfc-editor.org/rfc/rfc9865.html"),
            (
                UPDATE,
                entry(
                    5,
                    "normative-reference",
                    "https://www.rfc-editor.org/rfc/rfc9865.html#section-4",
                    "reference",
                ),
                "no update entry for https://www.rfc-editor.org/rfc/rfc9865.html",
            ),
            (
                REFERENCE,
                entry(4, "update", "https://www.rfc-editor.org/rfc/rfc2119.html", "reference"),
                "rfc2119.html is not a cataloged update",
            ),
            (ERRATUM, "", "missing source-manifest entry for EID 7696"),
            (CARDS[0], "", "section-1 has keywords without a card or exclusion: L12 MUST"),
            (CARDS[2], "", "section-1 has keywords without a card or exclusion: L16 MUST"),
            ("- Excluded keywords: L14: example text\n", "", "exclusion: L14 SHOULD"),
            (CARDS[0], "", "audited candidates without a card or exclusion: rfc7642-1-001"),
            (
                "- Excluded candidates: rfc7642-2-001: repeats section 1\n",
                "",
                "audited candidates without a card or exclusion: rfc7642-2-001",
            ),
            (
                "- Coverage: `complete`",
                "- Coverage: `not-applicable`",
                "needs a requirement that applies here",
            ),
            ("- Source lines: `L12`\n", "", "rfc7642-1-001: missing Source lines"),
            (
                "- Disposition: `excluded-informative`",
                "- Disposition: `inventory`",
                "section-2 is dispositioned as inventory but has no cards",
            ),
            (
                "- Disposition: `inventory`",
                "- Disposition: `metadata`",
                "section-1 has cards but is not dispositioned as inventory",
            ),
            ("`RFC 7642, RFC 9865`", "`RFC 7642`", "Affected RFCs must include RFC 9865"),
            (
                "`RFC 7642, RFC 9865`",
                "`RFC 7642, RFC 9865, RFC 9999`",
                "affected RFC 9999 has no traceability record",
            ),
        )
        original = self.path.read_text(encoding="utf-8")
        for old, new, expected in cases:
            with self.subTest(expected=expected):
                self.path.write_text(original, encoding="utf-8")
                self.replace(old, new)
                self.assert_error_contains(expected)

    def test_affected_rfcs_include_relationships_and_added_references(self):
        added = entry(
            7,
            "normative-reference",
            "https://www.rfc-editor.org/rfc/rfc7644.html#section-3",
            "reference",
        )
        no_relationship = "none [no-cross-rfc]: no cross-RFC relationship applies"
        target = "https://www.rfc-editor.org/rfc/rfc7644.html#section-3"
        for old, new in (
            (no_relationship, f"refines | RFC 7644 | {target}"),
            (no_relationship, f"refines|RFC 7644|{target}"),
            (ERRATUM, ERRATUM + added),
        ):
            with self.subTest(new=new):
                self.path.write_text(ready_record().replace(old, new), encoding="utf-8")
                self.repo.sync_dashboard()
                self.sign(self.commit())
                self.assert_error_contains("Affected RFCs must include RFC 7644")

    def test_exclusions_cannot_hide_other_text(self):
        for value, expected in (
            ("L14", "each Excluded keywords line must use"),
            ("L13: no keyword here", "L13 contains no keyword"),
            ("L14-L25: too wide", "must stay within L10-L20"),
            ("L12-L14: hides a card", f"L12 is excluded but claimed by rfc{RFC}-1-001"),
        ):
            with self.subTest(value=value):
                text = ready_record().replace("L14: example text", value)
                self.path.write_text(text, encoding="utf-8")
                self.assert_error_contains(expected)

    def test_only_an_own_section_can_exclude_keywords(self):
        exclusion = "- Excluded keywords: L14: example text\n"
        reference = support.source_entry(
            f"source-rfc{RFC}-007",
            kind="informative-reference",
            locator="https://www.rfc-editor.org/rfc/rfc7644.html#section-1",
            upstream_status="cited-informative",
            local_treatment="boundary",
            assessment="reviewed",
            disposition="reference",
        ).replace("- Notes:", exclusion + "- Notes:")
        text = ready_record().replace(exclusion, "").replace(ERRATUM, ERRATUM + reference)
        self.path.write_text(text, encoding="utf-8")
        self.assert_error_contains("only a cataloged section or appendix can exclude keywords")

    def test_candidate_exclusions_name_an_uncarded_candidate_and_a_reason(self):
        for value, expected in (
            ("rfc7642-2-001", "each Excluded candidates line must use"),
            ("rfc7642-2-009: no such duty", "rfc7642-2-009 is not an audited candidate"),
            ("rfc7642-1-001: hides a card", "rfc7642-1-001 is excluded but has a card"),
            ("rfc7642-1-003: wrong entry", f"not an audited candidate of {DOCUMENT}#section-2"),
        ):
            with self.subTest(value=value):
                text = ready_record().replace("rfc7642-2-001: repeats section 1", value)
                self.path.write_text(text, encoding="utf-8")
                self.assert_error_contains(expected)

    def test_card_cannot_use_the_id_of_a_candidate_from_another_section(self):
        unrelated = CARDS[0].replace("rfc7642-1-001", "rfc7642-2-001")
        self.path.write_text(ready_record() + unrelated, encoding="utf-8")
        self.assert_error_contains(f"candidate with this ID is at {DOCUMENT}#section-2")

    def test_updates_must_name_a_part_that_the_updating_rfc_has(self):
        self.replace("rfc9865.html#section-4", "rfc9865.html#section-999999")
        self.assert_error_contains("section-999999 is not a cataloged part of its RFC")

    def test_signature_cannot_move_to_another_reviewer_or_commit(self):
        self.close_record()
        (self.root / "src" / "unlinked.rs").write_text("// later\n", encoding="utf-8")
        later = self.commit()
        original = self.path.read_text(encoding="utf-8")
        for fields in (
            {"Audited_implementation_commit": later},
            {"Reviewer": "Bob Reviewer"},
            {"Reviewed_at": "2026-07-17T12:00:00Z"},
        ):
            with self.subTest(fields=fields):
                self.path.write_text(original, encoding="utf-8")
                self.set_metadata(**fields)
                self.assert_error_contains("Content digest does not match")

    def test_closing_commit_cannot_supply_gates_that_the_audited_commit_lacked(self):
        for name, value in (
            ("Implementation_audit", "initial"),
            ("Errata_review", "in-progress"),
            ("Source_manifest", "non-exhaustive"),
        ):
            with self.subTest(name=name):
                self.path.write_text(ready_record(), encoding="utf-8")
                ready = CHECKER.metadata_for(ready_record())
                self.set_metadata(**{name: value})
                commit = self.commit()
                field = name.replace("_", " ")
                self.sign(commit)
                self.set_metadata(**{name: ready[field]})
                self.assert_error_contains(f"changed since audited commit {commit}: {field}")

    def test_evidence_cannot_be_redirected_with_an_untracked_symlink(self):
        self.replace("[`// code`](../../src/lib.rs)", "[`// other`](../../src/alias.rs)")
        (self.root / "src" / "other.rs").write_text("// other\n", encoding="utf-8")
        self.commit()
        (self.root / "src" / "alias.rs").symlink_to("other.rs")
        self.assert_error_contains("must not use a symlink")

    def test_complete_inventory_needs_a_full_signature(self):
        commit = self.close_record()
        other = self.git("commit-tree", f"{commit}^{{tree}}", "-m", "unrelated")
        cases = (
            ({"Reviewer": "unavailable"}, "Reviewer must identify"),
            ({"Reviewed_at": "2026-07-16 12:00:00"}, "Reviewed at must be"),
            ({"Reviewed_at": "2026-7-16T12:00:00Z"}, "Reviewed at must be"),
            ({"Content_digest": "0" * 64}, "Content digest does not match"),
            ({"Audited_implementation_commit": commit[:12]}, "full audited commit SHA"),
            ({"Audited_implementation_commit": "a" * 40}, "not in the history of HEAD"),
            ({"Audited_implementation_commit": other}, "not in the history of HEAD"),
            ({"Independent_review": "in-progress"}, "Independent review: complete"),
            ({"Requirement_count": "4"}, "Requirement count: 3"),
            ({"Coverage_percentage": "99.0%"}, "Coverage percentage: 100.0%"),
            ({"Overall_coverage": "partial"}, "Overall coverage: complete"),
            ({"Errata_review": "in-progress"}, "Errata review: complete"),
            ({"Implementation_audit": "initial"}, "Implementation audit: complete"),
            ({"Source_manifest": "non-exhaustive"}, "Source manifest: exhaustive"),
        )
        original = self.path.read_text(encoding="utf-8")
        for fields, expected in cases:
            with self.subTest(fields=fields):
                self.path.write_text(original, encoding="utf-8")
                self.set_metadata(**fields)
                self.assert_error_contains(expected)

    def test_changed_content_invalidates_a_closed_record(self):
        self.close_record()
        original = self.path.read_text(encoding="utf-8")
        for old, new, changed in (
            ("validate one independently", "check one independently", f"rfc{RFC}-1-001"),
            ("L14: example text", "L14: other reason", f"source-rfc{RFC}-002"),
            ("RFC 7642, RFC 9865", "RFC 7642, RFC 7643, RFC 9865", "Affected RFCs"),
        ):
            with self.subTest(changed=changed):
                self.path.write_text(original, encoding="utf-8")
                self.replace(old, new)
                self.assert_error_contains(f": {changed}")
        self.path.write_text(original, encoding="utf-8")
        self.assertEqual(self.repo.errors(), [])

        candidates = CHECKER.candidates_path(self.root)
        committed = candidates.read_text(encoding="utf-8")
        audit = json.loads(committed)
        audit[str(RFC)]["report"] = "https://example.invalid/other-report"
        candidates.write_text(json.dumps(audit), encoding="utf-8")
        self.assert_error_contains(": candidates; reopen the record")
        candidates.write_text(committed, encoding="utf-8")

        self.repo.write_catalog(RFC, **CATALOG, text_sha256="1" * 64)
        self.assert_error_contains(": catalog; reopen the record")

    def test_evidence_outside_the_audited_commit_is_rejected(self):
        for name in ("src/lib.rs", "tests/trace.rs"):
            with self.subTest(name=name):
                path = self.root / name
                committed = path.read_text(encoding="utf-8")
                commit = self.commit()
                path.write_text(committed + "// uncommitted\n", encoding="utf-8")
                self.git("update-index", "--assume-unchanged", name)
                self.sign(commit)
                self.assert_error_contains(f"changed since audited commit {commit}: {name}")
                self.git("update-index", "--no-assume-unchanged", name)
                path.write_text(committed, encoding="utf-8")
                self.path.write_text(ready_record(), encoding="utf-8")
                self.repo.sync_dashboard()

    def test_replacement_objects_cannot_change_the_audited_commit(self):
        audited = self.close_record()
        digest = self.digest(audited)
        self.evidence.write_text("// code\n// replaced\n", encoding="utf-8")
        replacement = self.commit()
        self.git("replace", audited, replacement)
        self.assertIn("replaced", self.git("show", f"{audited}:src/lib.rs"))

        self.assertEqual(self.digest(audited), digest)
        self.assert_error_contains(f"changed since audited commit {audited}: src/lib.rs")

    def test_git_environment_cannot_redirect_the_audit(self):
        self.close_record()
        with mock.patch.dict(os.environ, GIT_DIR=str(self.root / "missing.git")):
            self.assertEqual(self.repo.errors(), [])

    def test_command_line_reports_the_gaps_and_the_digest(self):
        def run(*args: str) -> tuple[int, str]:
            output = io.StringIO()
            with contextlib.redirect_stdout(output), contextlib.redirect_stderr(io.StringIO()):
                status = CHECKER.main(["--root", str(self.root), *args])
            return status, output.getvalue()

        self.assertEqual(run("--gaps", str(RFC))[0], 0)
        self.set_metadata(Implementation_audit="initial")
        status, output = run("--gaps", str(RFC))
        self.assertEqual(status, 1)
        self.assertIn("requires Implementation audit: complete", output)

        sign = ("--digest", str(RFC), "--reviewer", REVIEWER, "--reviewed-at", REVIEWED_AT)
        self.commit()
        status, output = run(*sign)
        self.assertEqual(status, 1)
        self.assertNotIn("Content digest", output)

        self.set_metadata(Implementation_audit="complete")
        commit = self.commit()
        self.assertEqual(
            run(*sign),
            (
                0,
                "No machine-checkable gap. The human review remains.\n"
                f"Audited implementation commit: {commit}\n"
                f"Content digest: {self.digest(commit)}\n",
            ),
        )
        self.evidence.write_text("// code\n// uncommitted\n", encoding="utf-8")
        status, output = run(*sign)
        self.assertEqual(status, 1)
        self.assertNotIn("Content digest", output)


if __name__ == "__main__":
    unittest.main()
