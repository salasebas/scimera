# RFC Traceability

This directory is the canonical, requirement-oriented record of how
`scimera` relates to the published SCIM specifications. It records both crate
behavior and behavior deliberately left to an adapter or deployment. It is not
a claim that the crate is a complete SCIM server.

The public [support matrix](../support-matrix.md) remains the concise answer to
"what can I use today?" [Standards traceability](../standards-traceability.md)
is a stable index into these records. Detailed evidence belongs here so those
two documents do not drift into competing sources of truth.

RFC 7643 and RFC 7644 also have an
[inventory and closure contract prototype](closure-contract.md). It freezes
their candidate source denominators and defines exact-commit human closure
without claiming that the required reviews have happened.

## Authoritative sources

- [BCP 14: requirement-keyword interpretation](https://www.rfc-editor.org/info/bcp14)
- [RFC 7642: Definitions, Overview, Concepts, and Requirements](https://www.rfc-editor.org/info/rfc7642)
- [RFC 7643: Core Schema](https://www.rfc-editor.org/info/rfc7643)
- [RFC 7644: Protocol](https://www.rfc-editor.org/info/rfc7644)
- [RFC 9865: Cursor-Based Pagination](https://www.rfc-editor.org/info/rfc9865)
- [RFC 9944: Device Schema Extensions](https://www.rfc-editor.org/info/rfc9944)
- [RFC 9967: Security Event Token Profile](https://www.rfc-editor.org/info/rfc9967)

Each RFC record links its official HTML text and errata page. A review must
use the RFC text and accepted errata, not a blog post, generated summary, or a
keyword search alone.

## BCP 14 levels

BCP 14 defines equivalent spellings; this project stores the original spelling
and one canonical level so no meaning is lost.

| Original keyword | Canonical level | Meaning for this project |
|---|---|---|
| `MUST`, `REQUIRED`, `SHALL` | `must` | Required whenever its applicability condition holds |
| `MUST NOT`, `SHALL NOT` | `must-not` | Prohibited whenever its applicability condition holds |
| `SHOULD`, `RECOMMENDED` | `should` | Expected default; deviation requires a documented, understood reason |
| `SHOULD NOT`, `NOT RECOMMENDED` | `should-not` | Expected prohibition; deviation requires a documented, understood reason |
| `MAY`, `OPTIONAL` | `may` | Optional capability or behavior |
| No BCP 14 keyword | `unkeyed-normative` | An enforceable rule found in prose, ABNF, a schema table, or an invariant |
| No BCP 14 keyword | `definition` | Terminology or context tracked for interpretation, not automatically an implementation obligation |

Only uppercase keywords have the special BCP 14 meaning when the RFC invokes
BCP 14. `SHOULD` does **not** mean "put this behind a feature flag". A feature
flag may be a suitable API design for a genuinely optional capability, but the
requirement level and the activation mechanism are separate decisions.

A `MUST NOT` may be implemented by rejecting input, making an invalid state
unrepresentable, omitting prohibited output, or requiring an adapter control.
The requirement card must name the actual enforcement point; "validated" by
itself is not evidence.

Definitions are kept distinct from unkeyed normative rules. A definition card
may explain how the API models a term, but it is excluded from obligation
coverage unless a separate normative rule requires behavior based on it.

## Ownership and enforcement

Every requirement is assigned an owner:

- `crate`: fully enforceable in protocol types or helpers.
- `adapter`: requires routing, storage, authorization, execution, or another
  application boundary outside this crate.
- `deployment`: requires operational policy such as TLS, key management, rate
  limits, or audit controls.
- `shared`: the crate can enforce part, while an adapter or deployment must
  finish the behavior.
- `informational`: contextual material with no implementation obligation.

The enforcement field uses one or more of `compile-time`, `parse`,
`validation`, `operation`, `serialization`, `adapter-contract`, and
`documentation`.

## Coverage states

- `complete`: all behavior in the individual requirement card is implemented
  at its assigned boundary and has the required evidence.
- `partial`: some behavior or evidence exists, but a named part is missing.
- `missing`: the applicable behavior is not implemented.
- `not-applicable`: the requirement does not apply to this library boundary;
  the card must explain why and usually identify the real owner.

These states describe individual requirements. An RFC cannot be declared
complete merely because its section-level overview looks strong.

## Inventory and source-manifest stages

`Normative inventory` and `Overall coverage` are separate. Inventory uses
exactly these stages:

- `not-assessed`: only an honest, non-exhaustive placeholder manifest exists;
  no requirement cards are allowed.
- `candidate`: source entries or cards are audit candidates and have not been
  independently accepted.
- `reviewed`: every recorded manifest entry has a terminal disposition,
  independent review is complete, and the recorded structured content has
  review metadata plus a reproducible digest; the manifest may still be
  explicitly non-exhaustive.
- `complete`: the manifest is exhaustive, every entry is reviewed and
  terminally dispositioned, and all `inventory` locators reconcile exactly to
  requirement-card `Source` locators.

`Source manifest` is `non-exhaustive` or `exhaustive`. Each stable
`source-rfcNNNN-NNN` entry has:

- `Kind`: `document`, `front-matter`, `section`, `appendix`, `back-matter`,
  `erratum`, `normative-reference`, `informative-reference`, or `update`;
- `Locator`: the exact official RFC Editor document, section, appendix,
  named-part, or erratum URL appropriate for the kind;
- `Assessment`: `unassessed`, `candidate`, or `reviewed`;
- `Disposition`: `pending`, `inventory`, `metadata`, `excluded-legal`,
  `excluded-informative`, or `reference`;
- `Upstream status`: `unassessed`, `base-rfc`, `verified`,
  `held-for-document-update`, `reported`, `rejected`,
  `incorporated-normative`, `cited-informative`, or
  `standards-track-update`;
- `Local treatment`: `pending`, `base`,
  `document-update-compatibility`, `reported-hypothesis`,
  `rejected-non-change`, or `boundary`;
- concrete `Notes`.

`unassessed` and `candidate` entries remain `pending`. A `reviewed` entry must
have a terminal disposition and non-WIP provenance; it cannot use Upstream
status `unassessed` or Local treatment `pending`. Candidate entries may record
known terminal provenance while their disposition remains pending. Normalized
locators are unique within a record. Cards may share a source locator because
one RFC paragraph can contain several independently testable duties.

Erratum entries use exact RFC Editor `eidNNNN` URLs. The checker binds each EID
to a dated, checked-in RFC-to-EID catalog, currently cross-checked against the
official RFC Editor pages on 2026-07-16. Refresh that catalog from the official
pages whenever an errata review resumes or completes. `Errata review:
complete` means every cataloged EID is present exactly once, no other EID is
present, and every erratum entry is reviewed. RFCs whose catalog is empty must
not invent placeholder errata entries.

`Upstream status` records source provenance, while `Local treatment` records
how the project uses it. The checker permits `unassessed` / `pending` as the
WIP pair for every kind. Terminal provenance must use one of these exact
kind/status/treatment combinations:

| Kind | Upstream status | Local treatment |
|---|---|---|
| `document`, `front-matter`, `section`, `appendix`, `back-matter` | `base-rfc` | `base` |
| `normative-reference` | `incorporated-normative` | `boundary` |
| `informative-reference` | `cited-informative` | `boundary` |
| `update` | `standards-track-update` | `boundary` |
| `erratum` | `verified` | `base` |
| `erratum` | `held-for-document-update` | `document-update-compatibility` |
| `erratum` | `reported` | `reported-hypothesis` |
| `erratum` | `rejected` | `rejected-non-change` |

`cited-informative` means the referenced specification is cited for context;
it does not import the target specification's requirements or weaken the
target RFC's own requirement force. Candidate entries retain `Assessment:
candidate` and `Disposition: pending` until an independent semantic review
accepts them, even when their upstream status and planned local treatment are
known.

An RFC may also have a checked-in expected-inventory contract under
[`contracts/`](contracts/). The contract binds stable source IDs to exact
source semantics, binds present requirement cards to exact semantic contracts,
freezes the prerequisite-derived candidate payload behind a separately trusted
digest, and records the prerequisite artifact provenance. Candidate rows do
not become the completion denominator. A candidate contract keeps
`completion_denominator` null; human review must populate a separate mapping
that may split, merge, reclassify, add, or explicitly exclude candidate rows
with rationales. A `complete` inventory additionally needs exact card-ID
equality and exact semantic coverage for that reviewed denominator; neither a
matching count nor invented replacement IDs can establish completion. These
mechanical catalogs do not promote a candidate inventory to reviewed or
replace the section-by-section human audit.

Some legacy official HTML documents do not expose distinct stable fragments
for named front- or back-matter parts. Never invent a `#name-*` fragment in
that case. For legacy non-inventory parts, one `Kind: document` entry with the
exact document locator may act as a grouped surrogate. While it is a candidate,
enumerate every grouped part and its proposed disposition in `Notes`, keep the
entry at `Assessment: candidate` and `Disposition: pending`, and keep the
source manifest non-exhaustive. After independent review verifies that the
enumeration is exhaustive and every part has a terminal non-inventory
disposition, the surrogate may become `Assessment: reviewed` with terminal
container `Disposition: metadata`, and the manifest may become exhaustive.
Its Notes must enumerate every covered stable `part-rfcNNNN-*` identifier; a
general prose claim is not a reconciliation. Reviewed and complete contracts
require every other source part to have an exact reviewed live manifest entry,
and require exact live reconciliation of all normative references,
standards-track updates, and erratum locator/status/treatment tuples.
Unanchored normative or inventory prose still requires a distinct
source-locator design; the grouped surrogate does not make such prose eligible
for an exhaustive manifest.

## Record shape

Per-RFC records begin with an unassessed source manifest and advance through
the stages above as audit work is completed. Their section-level navigation
tables never count as manifest entries, cards, or active evidence. During the
literal audit, each normative statement becomes a stable card copied from [the
template](TEMPLATE.md):

```text
RFC text -> requirement ID -> owner/enforcement -> public API -> code
         -> tests -> fixture or explicit reason that no fixture applies
```

Requirement IDs use `rfcNNNN-SECTION-NNN`, for example
`rfc7644-3.4.2.2-001`. A statement with several independently testable duties
is split into several cards. `Actor` identifies the responsible protocol role
separately from `Applies when`, which records the trigger and applicability
condition rather than pretending a conditional duty is universal.

`Requirement categories` is a comma-separated set chosen from `bcp14`,
`unkeyed-prose`, `abnf`, `datatype-definition`, `schema-metadata`,
`cardinality`, `cross-field-invariant`, `discovery-shape`, and
`project-evidence`. Categories record how a duty was found; they never weaken
its original keyword or replace its owner and enforcement point.

Only live Markdown records count. Source entries must be ATX level-three
headings directly under the exact `## Source manifest` heading; cards must be
ATX level-three headings directly under the exact
`## Normative requirement inventory` heading. Headings inside backtick or
tilde fenced code, inside HTML comments, or under another level-two section
are not records. Before adding the first card, promote `Normative inventory`
from `not-assessed` to `candidate` and mark at least one manifest entry as a
candidate.

Manifest and card fields may continue onto Markdown list-item continuation
lines indented by at least two spaces or a tab. Parsing removes the
continuation indentation and surrounding whitespace, then joins physical
values with LF. Blank separator lines are preserved as LF only when the next
nonblank line is a valid continuation of the current field; blanks before a
new field or heading are not joined to the prior value. Those complete
normalized values participate in validation and the canonical digest.

Fixtures are required when a wire representation or RFC example materially
helps prove behavior. Otherwise an evidence field uses the structured form
`none [reason-code]: concrete prose`. Free-form `none`, `N/A`, and a bare
directory are not evidence.

Every card also records `Evidence status: planned|active`. `planned` links are
navigation only and can never support `partial` or `complete` coverage.
Active Public API, implementation, test, and fixture links must resolve to an
allowed local file and carry `#L<positive-line>`; line locators are range
checked and traversal or category escapes fail closed. `partial` and `complete`
require exact active implementation and test evidence. When fixture evidence
is present, at least one active `Tests` locator must point to the line where a
Rust `include_str!("literal/path")` or `include_bytes!("literal/path")`
invocation begins, and that literal must resolve to the exact linked fixture.
The invocation may wrap onto following lines. Comments, plain path strings, and
a consumer elsewhere in the same test file do not establish a pair. This is a
fail-closed structural check, not proof that the test executes at runtime.
Line ranges are counted from bytes, so `include_bytes!` fixtures need not be
UTF-8. Macro-shaped text inside Rust strings, raw strings, byte strings,
character literals, line comments, or nested block comments is not a
consumer.

Local evidence and documentation links are extracted only from live Markdown.
Link-looking text inside fenced code, HTML comments, or matching-backtick code
spans is ignored, as is a link opener escaped by an odd number of backslashes.
A live opener or one preceded by an even number of backslashes remains a link.

Cross-RFC relationships use either
`none [no-cross-rfc]: concrete prose` or one or more semicolon-separated
tuples:

```text
relation-type | RFC NNNN | https://www.rfc-editor.org/rfc/rfcNNNN.html#section-X
```

Allowed relation types are `constrains`, `delegates-to`, `depends-on`,
`implements`, `refines`, `reinforces`, `related`, and `supersedes`. The target
RFC number must match the exact official section/appendix locator, and duplicate
tuples are rejected. A relationship does not require the target RFC's cards to
exist yet.

## Review metadata and canonical digest

Before independent review, `Reviewer` and `Reviewed at` are `unavailable`.
Pre-review records may also leave both digest fields `unavailable`, or use a
valid candidate snapshot. `reviewed` and `complete` require:

- a non-placeholder reviewer identity;
- `Reviewed at` in strict UTC RFC 3339 form such as
  `2026-07-16T12:00:00Z`;
- `Audited implementation commit` containing the full 40-character lowercase
  Git SHA inspected by that reviewer;
- `Digest algorithm: sha256`;
- a 64-character lowercase hexadecimal `Content digest`.

Canonical serialization version 1 is reproducible and dependency-free:

1. Parse the record metadata, source-manifest entries, and requirement cards,
   including normalized list-item continuation lines.
2. Build one JSON object with keys `version` (`1`), `rfc`, `metadata`,
   `manifest`, and `cards`. Exclude only metadata keys `Digest algorithm` and
   `Content digest`. Keep every other parsed metadata value and every parsed
   manifest/card field, including relationships and evidence.
3. Sort manifest entries and cards by stable ID, sort each field map, then
   encode the whole object with Python-compatible UTF-8 JSON using
   `ensure_ascii=False`, `sort_keys=True`, and separators `(",", ":")`.
4. Prefix the JSON bytes with the UTF-8 bytes
   `scimera-rfc-traceability-v1\n`, then calculate SHA-256.

Any semantic metadata, manifest, card, relationship, or evidence mutation
after review invalidates the digest and requires recalculation and review.

For the RFC 7643 and RFC 7644 closure prototype, the per-record digest is one
input to a second canonical digest that also covers both inventory contracts
and the exact implementation commit. The resulting request is reviewed through
an external receipt so the commit does not try to contain its own identity.
Request generation and verification require that SHA to resolve to the exact
repository HEAD and byte-compare every closure-covered contract, record, and
checker path directly with its commit blob; index-filtered status is not
evidence of cleanliness. Candidate inventories emit an explicit `pre-closure`
request for comparison, while receipts remain ineligible until every contract
has a reviewed human denominator and every live inventory is reviewed or
complete.
See [the closure contract](closure-contract.md) for the commands, receipt
fields, mandatory independent reviews, and human-only gates.

## Audit workflow

1. Read every section, appendix, normative reference incorporated by the RFC,
   and the RFC Editor errata record.
2. Inventory uppercase BCP 14 statements and then manually inspect definitions,
   ABNF, tables, schema metadata, security requirements, and normative prose
   without a keyword.
3. Create or update requirement cards. Preserve the RFC's original keyword,
   applicability condition, and a concise paraphrase; link to the exact source
   section instead of copying long RFC passages.
4. Assign ownership and enforcement before judging implementation coverage.
5. Record exact cross-RFC relationships and link exact public API,
   implementation, tests, and fixtures. Use structured none reasons and keep
   planned work distinct from active evidence.
6. Have a reviewer independently compare the inventory with the RFC and
   complete errata catalog at the exact implementation commit. Record the
   reviewer identity, UTC timestamp, full Git SHA, and all other review
   metadata.
7. Recalculate the canonical digest last, after every reviewed semantic field
   and review-metadata value is final; any later mutation must make the old
   digest fail.
8. Run `python3 scripts/check_rfc_traceability.py`, its Python tests, and the
   tests required by [CONTRIBUTING.md](../../CONTRIBUTING.md) after the final
   digest calculation.

Keyword extraction may generate audit candidates, but it cannot prove the
inventory complete: requirements also live in tables, ABNF, definitions,
examples with normative surrounding text, and unkeyed security prose.

## When an RFC is complete

An RFC may be marked complete only when all of these gates are satisfied:

- `Source manifest` is `exhaustive`; all entries are reviewed, terminally
  dispositioned, unique by normalized locator, and reconciled to cards.
- `Normative inventory` is `complete` after a section-by-section audit.
- `Errata review` is `complete`; the dated EID catalog has been refreshed,
  reconciles exactly to reviewed manifest entries, and every applicable
  erratum is reflected or explained.
- Every applicable requirement has an owner, enforcement point, and coverage.
- Every `complete` requirement has active exact implementation plus test
  evidence; wire behavior also links a fixture consumed by a linked test or
  gives a structured reason why no fixture applies.
- Every `partial`, `missing`, and `not-applicable` card explains the gap or
  boundary without hiding it from the public support matrix.
- `Independent review` is `complete`.
- Review identity, UTC timestamp, audited implementation commit, SHA-256
  algorithm, and canonical content digest are present and valid.
- The structural checker and all relevant all-feature Rust tests pass.

Until the normative inventory stage is `complete`, no percentage is published. A
percentage over an unknown denominator would look precise while being
misleading. Once the inventory is audited, percentages may be computed from
individual cards. The checker calculates the complete requirement percentage
as `complete / (complete + partial + missing)`; `not-applicable` and
`definition` cards are excluded from that denominator. Percentages may also be
broken down by owner for analysis, but they still do not amount to
interoperability certification.

Numeric percentages are published only in a per-RFC `Coverage percentage`
field and its checker-synchronized dashboard row. The README, support matrix,
and standards index link to that dashboard instead of carrying free-form
percentage claims.

## Automation boundary

`scripts/check_rfc_traceability.py` validates the shape of this documentation:
the six RFC records, official source manifests, audit and review metadata,
canonical digest, allowed values, unique requirement IDs and locators,
cross-RFC relationships, exact active evidence, fixture consumption, and local
links. Errors are aggregated in deterministic record/field order so one run
gives maintainers an actionable repair list. It deliberately does not declare
semantic RFC conformance. That conclusion requires the human audit and
independent review described above.

For RFC 7643 and RFC 7644 it additionally validates the declarative inventory
contracts, frozen prerequisite provenance, complete current errata sets,
source-part membership, immutable candidate payloads, separate human completion
denominators, complete card semantics, and exact four-domain source
reconciliation after promotion. Its closure modes emit an exact-blob-bound
pre-closure or closure request, or verify a separately retained human receipt.
JSON duplicate keys and review-kind field overposting fail closed.
Receipt reviewer IDs are normalized for alias comparison but are not
authenticated by this checker. Additional affected RFCs require their evidence
to enter a newly generated request. The checker never produces a review verdict
or promotes a candidate contract.
