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
- Affected RFCs: `unavailable`
- Content digest: `unavailable`
- Audited implementation commit: `unavailable`
- Overall coverage: `not-assessed`
- Requirement count: `unavailable`
- Coverage percentage: `unavailable`

Do not promote the inventory, review, digest, or coverage fields until the
gates in [the traceability method](README.md) are met. Delete this
instructional paragraph in a real RFC record. Section-overview links remain
navigation and never count as manifest entries or active evidence.

## Scope

Explain what the RFC defines and how it intersects the protocol-engine
boundary. State important adapter and deployment responsibilities.

## Current section-level evidence

This overview helps navigation; it is not the normative inventory.

| Section and operation | Actor and direction | Coverage and owner | Public call and feature | Enforcement, tests, and fixtures | Gap or caller duty |
| --- | --- | --- | --- | --- | --- |
| [§X](https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X) and operation | Provider receiving a request | `partial`, `shared` | Method and required options | Link source, assertion, and input | State who finishes the operation |

Split rows when direction, role, or configuration changes the outcome. Include
missing capabilities. Link the [support matrix](../support-matrix.md) to this
overview until the inventory admits a card. See [PATCH rollback](../support-matrix.md#patch-rollback)
for an example of the same rule on two paths.

## Source manifest

Add one entry for every source part, normative reference, update, and erratum in
the [source catalog](README.md#source-catalogs). Declare the manifest
`exhaustive` when none is missing. Locators must be exact official URLs and
unique after normalization. Every cataloged erratum needs an entry from the
start.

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
- Source lines: `L10-L12`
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
- Public API: [`pub mod v2;`](../../src/lib.rs)
- Implementation: [`pub mod v2;`](../../src/lib.rs)
- Tests: [`fn strict_validation_requires_user_name(`](../../tests/validation.rs)
- Fixtures: none [no-wire-format]: this duty has no material wire representation
- Notes: state the remaining gap, deviation rationale, errata impact, or `none`

For `not-applicable`, the Notes field must contain a concrete reason. For
`complete` or `partial`, implementation and test evidence must be `active`.
Active evidence quotes text that occurs exactly once in the linked file. The
[method](README.md#record-shape) explains evidence anchors, fixture consumers,
and `Source lines`. Planned links never satisfy a coverage claim. Evidence
categories without a link use `none [reason-code]: concrete prose`.

Cards count only as live ATX level-three headings directly under the exact
`## Normative requirement inventory` heading; source entries have the same
rule under `## Source manifest`. Fenced, commented, or wrong-parent examples
do not count. A field may use continuation lines indented by at least two
spaces or a tab. The checker strips that indentation and surrounding
whitespace and joins physical values with LF. Blank separator lines are
preserved only when followed by a valid continuation; blanks before another
field or heading are not joined. The full normalized value participates in
validation and the digest.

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
