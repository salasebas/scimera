# RFC Traceability

This directory is the canonical, requirement-oriented record of how
`scimera` relates to the published SCIM specifications. It records both crate
behavior and behavior deliberately left to an adapter or deployment. It is not
a claim that the crate is a complete SCIM server.

The public [support matrix](../support-matrix.md) remains the concise answer to
"what can I use today?" [Standards traceability](../standards-traceability.md)
is a stable index into these records. Detailed evidence belongs here so those
two documents do not drift into competing sources of truth.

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

## Source catalogs

[`sources/rfcNNNN.json`](sources) lists what each official RFC contains. It
holds the SHA-256 of the published text, the line range of every numbered
section and appendix, and the line of every uppercase BCP 14 keyword. It also
lists the normative references, the updating RFCs, and every erratum with its
status. [`rfc_sources.py`](../../scripts/rfc_sources.py) derives these files.
Do not edit them by hand. [Source freshness](coverage.md#source-freshness)
explains how to compare them with the RFC Editor.

A catalog contains facts only. The Markdown record contains the decisions
about those facts.

[`sources/candidates.json`](sources/candidates.json) is different. It counts
the duties that the baseline audits found in each section, including rules
without a keyword. Each count stands for IDs numbered from `001`: three duties
in section 1.1 are `rfc7643-1.1-001` to `rfc7643-1.1-003`. The linked reports
hold their wording. `other_sections` lists the IDs whose rule is in a different
section than the ID says. People made this list, so it can be incomplete or wrong.

## Inventory and source-manifest stages

`Normative inventory` and `Overall coverage` are separate. Inventory uses
exactly these stages:

- `not-assessed`: only a non-exhaustive placeholder manifest exists. No
  requirement cards are allowed.
- `candidate`: audit work is in progress or waits for independent review.
- `complete`: the record is closed. A reviewer signed its content at an exact
  commit, and nothing they signed has changed.

`Source manifest` is `non-exhaustive` or `exhaustive`. An `exhaustive`
manifest has an entry for every source part in the catalog. Each stable
`source-rfcNNNN-NNN` entry has:

- `Kind`: `document`, `section`, `appendix`, `erratum`,
  `normative-reference`, `informative-reference`, or `update`;
- `Locator`: the exact official RFC Editor document, section, appendix, or
  erratum URL appropriate for the kind;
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
- concrete `Notes`;
- `Excluded keywords`, only for a section or appendix with keywords that state
  no duty of their own. Write one `L10-L12: reason` line per exclusion;
- `Excluded candidates`, only for audited candidates that get no card. Write one
  `rfc7643-1.1-003: reason` line per exclusion.

`unassessed` and `candidate` entries remain `pending`. A `reviewed` entry has a
terminal disposition and non-WIP provenance. It means that the author compared
the entry with the source. Only the record-level signature means independent
review. Candidate entries may record known provenance while their disposition
remains pending. Normalized locators are unique within a record. Cards may
share a source locator because one RFC paragraph can contain several
independently testable duties.

The `document` entry covers the front matter and the unnumbered back matter,
which have no stable fragment in older RFCs. A normative reference that is not
an RFC uses its own entry in the source, such as `rfc9944.html#BLE54`. Add
further `normative-reference` entries when binding prose incorporates a
document that the formal reference list omits.

Every cataloged erratum needs a manifest entry with the cataloged status at
every stage. `Errata review: complete` also requires each entry to be reviewed.
Keep source IDs stable as entries arrive. Assign a new unused ID instead of
renumbering records.

`Upstream status` records source provenance, while `Local treatment` records
how the project uses it. The checker permits `unassessed` / `pending` as the
WIP pair for every kind. Terminal provenance must use one of these exact
kind/status/treatment combinations:

| Kind | Upstream status | Local treatment |
|---|---|---|
| `document`, `section`, `appendix` | `base-rfc` | `base` |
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

### Keyword accounting

A card cites the lines of the published text that state its duty in
`Source lines`, for example `L871` or `L871-L874, L880`. Use the line numbers
of `https://www.rfc-editor.org/rfc/rfcNNNN.txt`. The checker rejects lines
outside the card's section, and a keyword that the cited lines do not contain.
Cite only the lines that state the duty.

Before a record can close, each keyword in the catalog needs a card that cites
its line with the same `Original keyword`, or an exclusion. If one line repeats
a keyword, each occurrence needs its own card. A card for a rule without a
keyword cites the lines of the rule and uses `Original keyword: NONE`.

Keyword accounting finds omitted keywords. It cannot tell whether a card states
the duty correctly.

### Candidate accounting

Before a record can close, each audited candidate needs a card with its ID and
section, or an exclusion on the manifest entry of that section. To split a candidate, keep its ID on one card and give the others
unused IDs. To merge candidates, exclude all but one and name the remaining card
in the reason. A newly found duty gets an unused ID.

This finds an unkeyed rule that the baseline audits listed and the record
dropped. It cannot find a rule that the audits also missed. The reviewer reads
the RFC for that.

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
allowed local file. The label quotes text that occurs exactly once in that
file, in one pair of backticks:

```text
[`fn plans_bulk_dependencies(`](../../tests/bulk.rs)
[limits, `pub fn validate_with_limits(`](../../src/v2/bulk/request.rs)
```

The quoted text finds its line wherever it moves. A deleted, renamed, or
duplicated target fails the check. Line locators such as `#L42` are rejected
because they keep passing after the code moves away.

`partial` and `complete` require active implementation and test evidence. When
fixture evidence is present, at least one active `Tests` anchor must be on the
line where a Rust `include_str!("literal/path")` or
`include_bytes!("literal/path")` invocation begins, and that literal must
resolve to the linked fixture. The invocation may wrap onto following lines.
Comments, plain path strings, macro-shaped text inside Rust literals, and a
consumer elsewhere in the same file do not establish a pair. The check does not
prove that the test executes.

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

## Review signature

`Affected RFCs` lists the tracked RFCs whose text or updates this record had to
consider, for example `RFC 7643, RFC 7644, RFC 9865, RFC 9967`. The author
proposes the set and the reviewer confirms it. The checker requires the record's
own RFC, its updating RFCs, its tracked normative references in the catalog or
the manifest, and every tracked RFC that a card relates to. Only a person can tell whether another one belongs.

These fields stay `unavailable` until the record closes:

- `Reviewer`: the person who signed;
- `Reviewed at`: a UTC timestamp such as `2026-07-16T12:00:00Z`;
- `Content digest`: the SHA-256 that the checker prints for the audited commit;
- `Requirement count` and `Coverage percentage`: both calculated from the cards.

`Audited implementation commit` must be the full SHA of the reviewed commit
when the record closes. Before that, it may name the commit of the latest
implementation audit.

The digest covers the affected RFCs, the source manifest, errata, and
implementation audit states, the source catalog, the candidate list,
every manifest entry, every card, and the bytes of every file that active
evidence links. It also covers the audited commit, the reviewer, and the
timestamp, so a signature cannot move to another commit or person. For a closed
record, the checker reads the audited commit from Git and requires all of the
following:

- the commit is in the history of `HEAD`;
- its content, reviewer, and timestamp produce the recorded digest;
- the working tree still has the same content.

A later change to a card, an exclusion, an erratum status, or a linked file
fails the check and names what changed.

## Audit workflow

1. Read every section, appendix, normative reference incorporated by the RFC,
   and the RFC Editor errata record.
2. Inventory uppercase BCP 14 statements. Then inspect definitions, ABNF,
   tables, schema metadata, security requirements, and normative prose without
   a keyword.
3. Create or update requirement cards. Preserve the RFC's original keyword,
   applicability condition, and a concise paraphrase. Link to the exact source
   section instead of copying long RFC passages.
4. Assign ownership and enforcement before judging implementation coverage.
5. Record exact cross-RFC relationships and link exact public API,
   implementation, tests, and fixtures. Use structured none reasons and keep
   planned work distinct from active evidence.
6. List the remaining machine-checkable gaps:

   ```sh
   python3 scripts/check_rfc_traceability.py --gaps 7643
   ```

## Close a record

Closing takes two pull requests because a commit cannot contain its own SHA.
Squash merges also discard the commits of a pull request, so review the commit
on `main`.

1. Merge the content with every entry reviewed, every gate except the
   signature met, and the inventory still at `candidate`. `--gaps` must report
   nothing.
2. The reviewer checks out that commit on `main`, refreshes the official files,
   and runs the [catalog comparison](coverage.md#source-freshness).
3. The reviewer is a person who did not write the inventory. They confirm the
   affected RFC set, compare the inventory with the literal RFC text and
   errata, and check that the evidence proves each claim. Reports from
   automated reviewers are input. They do not replace the signature.
4. The reviewer prints the commit and digest to sign. The command refuses a
   commit that still has gaps:

   ```sh
   python3 scripts/check_rfc_traceability.py --digest 7643 \
     --reviewer "Reviewer Name" --reviewed-at 2026-07-16T12:00:00Z
   ```

5. Open a second pull request that changes only the metadata of the record and
   its dashboard row. Set `Normative inventory` and `Independent review` to
   `complete`. Set the overall coverage, the signature, the count, and the
   percentage. If the coverage, the count, or the percentage is wrong, the
   checker prints the right value. The reviewer approves that pull request from their own account.

To reopen a closed record, revert the second pull request. Do this in the same
pull request as the change that invalidates the signature. Then repeat the
steps for a new commit. The diff between both audited commits shows what to
review again.

A regular SCIM change does not need a separate confirmation of its RFC set.
Pull request review covers it. The confirmation in step 3 belongs to closing a
record.

Keyword extraction may generate audit candidates, but it cannot prove the
inventory complete: requirements also live in tables, ABNF, definitions,
examples with normative surrounding text, and unkeyed security prose.

## When an RFC is complete

An RFC may be marked complete only when all of these gates are satisfied:

- `Source manifest` is `exhaustive`. All entries are reviewed, terminally
  dispositioned, and reconciled to cards.
- Every keyword in the source catalog has a card or a reasoned exclusion.
- `Errata review` and `Implementation audit` are `complete`.
- Every applicable requirement has an owner, enforcement point, and coverage.
- Every `complete` requirement has active implementation and test evidence.
  Wire behavior also links a fixture consumed by a linked test, or gives a
  structured reason why no fixture applies.
- Every `partial`, `missing`, and `not-applicable` card explains the gap or
  boundary without hiding it from the public support matrix.
- `Independent review` is `complete`, with a valid signature over the audited
  commit.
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

[`check_rfc_traceability.py`](../../scripts/check_rfc_traceability.py) works
offline. It validates the shape of the records and compares them with the source
catalogs, the evidence files, and Git. It reports all errors in one run. It
cannot tell whether a paraphrase is right, whether an unkeyed rule is missing,
whether a test proves its card, or who the reviewer is. Those answers need the
independent review described above.
