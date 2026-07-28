# RFC NNNN Traceability

- Standard: `RFC NNNN`
- Status: `Informational | Proposed Standard`
- Official URL: https://www.rfc-editor.org/info/rfcNNNN
- Full text: https://www.rfc-editor.org/rfc/rfcNNNN.html
- Errata: https://www.rfc-editor.org/errata/rfcNNNN
- Source manifest: `non-exhaustive`
- Normative inventory: `not-assessed`
- Errata review: `not-started`
- Implementation audit: `not-started`
- Independent review: `not-started`
- Reviewer: `unavailable`
- Reviewed at: `unavailable`
- Digest algorithm: `unavailable`
- Content digest: `unavailable`
- Audited implementation commit: `unavailable`
- Overall coverage: `not-assessed`
- Requirement count: `unavailable`
- Coverage percentage: `unavailable`

Do not promote the inventory, review, digest, or coverage fields until the
gates in [the traceability method](README.md) are met. Delete this
instructional paragraph in a real RFC record. Section-overview links remain
navigation and never count as manifest entries or active evidence.

If this RFC has a declarative inventory contract under [`contracts/`](contracts/),
record its candidate or reviewed stage here without copying its denominator
into prose. A candidate contract may seed cards but cannot certify completion;
its `completion_denominator` remains null. Human review must separately map,
split, merge, reclassify, add, or explicitly exclude candidate rows with
rationales before promotion. At reviewed or complete stages every final card
semantic and every source part must reconcile to that reviewed contract and a
reviewed live manifest entry or explicitly enumerated grouped surrogate. The
live manifest must also exactly reconcile normative references,
standards-track updates, and every erratum locator/status/treatment tuple.
Use the [exact-commit closure protocol](closure-contract.md) only after the
implementation commit exists. Covered paths are byte-compared with exact
commit blobs rather than trusted through Git status. Candidate content emits a
pre-closure request, not a receipt-eligible closure. Do not fabricate human
review metadata or check a self-referential receipt into that commit.

## Scope

Explain what the RFC defines and how it intersects the protocol-engine
boundary. State important adapter and deployment responsibilities.

## Current section-level evidence

This overview helps navigation; it is not the normative inventory.

| RFC section | Coverage | Owner | Public API and implementation | Tests and fixtures | Known gap |
|---|---|---|---|---|---|
| [§X](https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X) | `partial` | `shared` | Link API and source | Link tests and fixtures | State the missing behavior or evidence |

## Source manifest

Declare this metadata `exhaustive` only after every source part and erratum has
a stable entry and a reviewed terminal disposition. Each source part must have
a stable entry directly or, for eligible legacy non-inventory parts without
distinct official fragments, through the reviewed grouped-document surrogate
defined in [the method](README.md). Locators must be exact official URLs and
unique after normalization.

For `erratum` entries, use only the exact RFC Editor `eidNNNN` URLs assigned to
this RFC in the checker's dated catalog. Refresh that catalog from the official
RFC Editor errata page whenever review resumes or completes. A complete errata
review contains the exact cataloged set, all marked reviewed; an RFC with an
empty catalog has no erratum entries.

### source-rfcNNNN-001

- Kind: `document`
- Locator: https://www.rfc-editor.org/rfc/rfcNNNN.html
- Assessment: `unassessed`
- Disposition: `pending`
- Upstream status: `unassessed`
- Local treatment: `pending`
- Notes: non-exhaustive placeholder pending literal source and errata inventory

## Normative requirement inventory

Inventory status: `not-assessed`. No cards have been audited yet.

Before copying the first card, change `Normative inventory` and this status to
`candidate`, then mark at least one source-manifest entry as `candidate`.
`not-assessed` records cannot contain cards. Copy the following card once for
each normative statement. Do not copy RFC prose verbatim beyond a short phrase
needed for identification.

### rfcNNNN-X.Y-001

- Source: https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X.Y
- Original keyword: `MUST`
- Canonical level: `must`
- Actor: SCIM resource producer
- Applies when: always
- Requirement categories: `bcp14`
- Owner: `crate`
- Enforcement: `validation`
- Coverage: `partial`
- Summary: concise paraphrase of the independently testable duty
- Cross-RFC relationships: none [no-cross-rfc]: no direct cross-RFC relationship applies
- Evidence status: `active`
- Public API: [public item or guide](../../src/lib.rs#L1)
- Implementation: [implementation evidence](../../src/lib.rs#L1)
- Tests: [test assertion](../../tests/validation.rs#L1)
- Fixtures: none [no-wire-format]: this duty has no material wire representation
- Notes: state the remaining gap, deviation rationale, errata impact, or `none`

For `not-applicable`, the Notes field must contain a concrete reason. For
`complete` or `partial`, implementation and test evidence must be `active`,
category-correct, and exact. Every active local evidence link identifies a
file plus `#L<positive-line>`; directories and broad links are invalid. For a
linked fixture, an active `Tests` line locator must point exactly where a Rust
`include_str!("literal/path")` or `include_bytes!("literal/path")` invocation
begins, and the literal must resolve to that fixture. A comment, plain string,
or consumer elsewhere in the file does not count. Planned links never satisfy
a coverage claim. Evidence categories without a link use
`none [reason-code]: concrete prose`.

Cards count only as live ATX level-three headings directly under the exact
`## Normative requirement inventory` heading; source entries have the same
rule under `## Source manifest`. Fenced, commented, or wrong-parent examples
do not count. A field may use continuation lines indented by at least two
spaces or a tab. The checker strips that indentation and surrounding
whitespace and joins physical values with LF. Blank separator lines are
preserved only when followed by a valid continuation; blanks before another
field or heading are not joined. The full normalized value participates in
validation and the digest.

Link-looking text in fenced code, HTML comments, or matching-backtick code
spans is not evidence, and neither is a link opener escaped by an odd number
of backslashes. Exact line bounds are counted from bytes so binary fixtures are
supported. Macro-shaped text in Rust strings, raw strings, byte strings,
character literals, or nested comments does not prove fixture consumption.

Cross-RFC relationships use structured none as above or semicolon-separated
`type | RFC NNNN | exact official section/appendix URL` tuples. The target RFC
number and URL must match.

Use `Original keyword: NONE` with canonical level `unkeyed-normative` for an
obligation without a BCP 14 keyword. Use `definition` only for non-obligatory
terminology or context; definition cards do not enter the coverage denominator.
Keep `Actor` separate from the trigger/applicability recorded by `Applies
when`. Classify every card with one or more comma-separated requirement
categories from the traceability method.

## Known gaps and next audit work

- List known implementation, API, test, fixture, and documentation gaps.
- Identify the next RFC sections to audit literally.
