# RFC traceability closure

## Status

Proposed

## Context

[Issue 53](https://github.com/salasebas/scimera/issues/53) asks how a closed RFC
record can prove that its inventory is exhaustive and that its evidence is the
evidence that a reviewer saw. Three problems existed on `main`:

- The checker froze a list of 122 requirement IDs for RFC 7643 and had no list
  for RFC 7644. The list came from a plan, not from the RFC. The
  [issue 49 baseline](https://github.com/salasebas/scimera/issues/49) says that
  matching it cannot establish completeness.
- Evidence used line locators. The checker only tested that the line existed.
  Several RFC 7642 cards pointed at blank or unrelated lines after normal edits.
- The digest covered the record but not the evidence files, and nothing compared
  the audited commit with Git.

[Pull request 66](https://github.com/salasebas/scimera/pull/66) tried to solve
these problems. Its last review found four defects.

## Options

1. Copy every candidate requirement into JSON contracts and verify a receipt
   stored outside the repository, as pull request 66 does. The records and the
   contracts then hold the same decisions twice, about 5,000 lines of them. CI
   cannot check a receipt that it does not have.
2. Commit the RFC texts and derive the source parts during each check. This
   needs no generated catalog, but adds about 17,000 lines of third-party text.
3. Derive a small catalog of facts from the official files. Keep every decision
   in the Markdown record, and sign the record with a second commit.
4. Store the signature as a signed Git tag or a GitHub review only. This
   authenticates the reviewer, but an offline check cannot read a GitHub review,
   and a tag does not show in the record that readers open.

## Decision

Use option 3.

- `docs/rfcs/sources/rfcNNNN.json` holds the source parts, keyword lines,
  references, updates, and errata. A script derives it from the official files.
- The record holds the decisions. A closed record accounts for each cataloged
  part and each uppercase keyword with a card or a reasoned exclusion.
- Active evidence quotes text that occurs once in the linked file.
- The signature is a metadata change in a later commit. Its digest covers the
  decisions, the catalog, and the bytes of the evidence files. The checker
  recomputes it from the audited commit and from the working tree.
- The `reviewed` inventory stage, the frozen ID list, and digests on unreviewed
  records are gone. A record is open or closed.

A person confirms the affected RFC set when a record closes.
[Pull request 119](https://github.com/salasebas/scimera/pull/119) removed that
confirmation from regular SCIM changes, and this decision does not restore it.

The [method](../rfcs/README.md#close-a-record) has the steps.

## Consequences

- An omitted section, reference, update, erratum, or keyword blocks closure. An
  omitted rule without a keyword does not. Only the reviewer can find it.
- A change to any linked evidence file reopens the record until someone reviews
  it again. Code that no card links is not covered.
- The checker cannot authenticate the reviewer or prove independence. The
  approval of the closing pull request does that.
- An edited catalog passes offline checks. The comparison with the RFC Editor,
  which the reviewer runs before signing, finds it.
- Closing takes two pull requests. CI needs the full Git history.
