# RFC NNNN Traceability

- Standard: `RFC NNNN`
- Status: `Informational | Proposed Standard`
- Official URL: https://www.rfc-editor.org/info/rfcNNNN
- Full text: https://www.rfc-editor.org/rfc/rfcNNNN.html
- Errata: https://www.rfc-editor.org/errata/rfcNNNN
- Normative inventory: `incomplete`
- Errata review: `not-started`
- Implementation audit: `not-started`
- Independent review: `not-started`
- Overall coverage: `not-assessed`
- Requirement count: `unavailable`
- Coverage percentage: `unavailable`

Do not change `Normative inventory` or `Independent review` to `complete`
until the gates in [the traceability method](README.md) are met. Delete this
instructional paragraph in a real RFC record.

## Scope

Explain what the RFC defines and how it intersects the protocol-engine
boundary. State important adapter and deployment responsibilities.

## Current section-level evidence

This overview helps navigation; it is not the normative inventory.

| RFC section | Coverage | Owner | Public API and implementation | Tests and fixtures | Known gap |
|---|---|---|---|---|---|
| [§X](https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X) | `partial` | `shared` | Link API and source | Link tests and fixtures | State the missing behavior or evidence |

## Normative requirement inventory

Inventory status: `incomplete`. No cards have been audited yet.

Copy the following card once for each normative statement. Do not copy RFC
prose verbatim beyond a short phrase needed for identification.

### rfcNNNN-X.Y-001

- Source: https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X.Y
- Original keyword: `MUST`
- Canonical level: `must`
- Applies when: always
- Owner: `crate`
- Enforcement: `validation`
- Coverage: `partial`
- Summary: concise paraphrase of the independently testable duty
- Public API: [public item or guide](../../src/lib.rs)
- Implementation: [implementation evidence](../../src/lib.rs)
- Tests: [test evidence](../../tests)
- Fixtures: none — explain why a fixture is not relevant
- Notes: state the remaining gap, deviation rationale, errata impact, or `none`

For `not-applicable`, the Notes field must contain a concrete reason. For
`complete` or `partial`, implementation and test evidence must be present.
Use `Original keyword: NONE` with canonical level `unkeyed-normative` for an
obligation without a BCP 14 keyword. Use `definition` only for non-obligatory
terminology or context; definition cards do not enter the coverage denominator.

## Known gaps and next audit work

- List known implementation, API, test, fixture, and documentation gaps.
- Identify the next RFC sections to audit literally.
