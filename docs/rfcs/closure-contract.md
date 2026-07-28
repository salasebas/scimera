# RFC Inventory and Closure Contract Prototype

This is the candidate design produced for
[issue 53](https://github.com/salasebas/scimera/issues/53) under the
[RFC 7643 and RFC 7644 conformance map](https://github.com/salasebas/scimera/issues/48).
It is deliberately a prototype contract, not a claim that either RFC inventory
has received human acceptance or that either RFC is completely implemented.

## Decision proposed for review

Keep the omission-sensitive inventory in dependency-free, declarative JSON and
keep the human closure receipt outside the implementation commit. The two
pieces have different lifetimes:

- [`rfc7643.json`](contracts/rfc7643.json) and
  [`rfc7644.json`](contracts/rfc7644.json) freeze source parts, incorporated
  normative references, standards-track updates, the complete current RFC
  Editor errata catalog, candidate requirement rows, and the exact prerequisite
  provenance from issues 49 and 50. A separately trusted digest in the checker
  binds every value in that prerequisite-derived payload, not merely its counts.
- The Markdown RFC records remain the canonical place for implementation
  coverage and active evidence. A candidate baseline row is not a coverage
  claim and cannot promote a record.
- A generated closure request binds both JSON contracts and both Markdown
  records to one exact implementation commit. Human reviews are supplied in a
  separate receipt retained with the pull request or other review system.

The receipt stays external because a file in a commit cannot safely contain
the identity of the commit containing that file: changing the embedded commit
changes the commit again. An external receipt avoids that self-reference while
still making later contract, record, or commit changes invalidate the canonical
digest.

## Frozen candidate proof

| RFC | Source parts | Normative references | Updates | Candidate rows | Errata reconciliation |
|---|---:|---:|---:|---:|---|
| RFC 7643 | 57 | 18 | 4 | 122 | 40 total: 16 verified, 12 held for document update, 7 reported, 5 rejected |
| RFC 7644 | 64 | 17 | 2 | 294 | 18 total: 5 verified, 6 held for document update, 7 reported, 0 rejected |

The domain-separated candidate payload digests are
`522ac3801f3ef678f6d826db3123c36033cf119479fc57954c429211e91c81e7`
for RFC 7643 and
`a3401115421bcdaf8364635496af197e9eb64ea4316da1a62432cfec64a44885`
for RFC 7644. The checker stores these independently from the JSON contracts.
Count-preserving replacement of a source part, normative reference, update,
erratum, candidate ID, source, or semantic column therefore fails validation.

The prerequisite audit date for both catalogs is 2026-07-26. Their EID sets
and status counts were rechecked against the official RFC Editor errata pages
on 2026-07-27; that recheck did not promote either candidate catalog.

The RFC 7643 contract is derived from the closed issue 49 artifact at commit
`800b5dcbe8323f4b429a526c52c1079817ed82b8`. The RFC 7644 contract is derived
from the closed issue 50 artifact at commit
`bc1d61bbe41abf6e4afc323f47938250e6f84cae`. Each contract records the exact
artifact path, Git blob identity, report SHA-256, official-text SHA-256, and
audit date. The checker rejects any mismatch with those prerequisite anchors.

Every candidate row has a stable requirement ID, exact official source
locator, requirement level, actor and applicability or direction, owner and
enforcement point, and required outcome. A row whose source is absent from the
source-part catalog is rejected. The checker also rejects a missing part,
changed prerequisite provenance, a missing or extra candidate row, and any
missing or extra RFC Editor erratum.

RFC 7643's four update entries deliberately keep two scopes distinct. RFC
9865 section 4 and RFC 9967 section 4 describe the currently tracked runtime
discovery additions. RFC 9865 section 6 and RFC 9967 section 7 are retained as
update/IANA traceability effects for the affected schema registrations and the
SCIM Event URIs registry; they do not broaden this prototype's runtime
implementation scope.

`candidate_requirements` preserves the six prerequisite columns in order:
stable ID, exact source, source/level, actor/direction/condition,
owner/enforcement, and required outcome. Those immutable baseline columns are
not silently parsed into final card judgments. The separate reviewed
denominator uses named semantic fields because its values are the human's
actual card contract.

The catalogs have stage `candidate` and their `completion_denominator` is
`null`. Candidate rows are immutable audit inputs, not the final coverage
denominator. Only a human review may populate a separate denominator and change
the stage to `reviewed`. That denominator records final IDs, every card semantic
field, mappings back to candidate rows, explicit exclusions with rationales,
and the pinned candidate digest. One candidate may map to several final rows,
several candidates may map to one final row, semantics may be reclassified,
and newly discovered rows may be added with a review rationale. Every candidate
must be mapped or explicitly excluded. The checker deliberately rejects a
candidate stage flip without this separate reconciliation.

At `reviewed` or `complete`, every live card must exactly match the final
denominator for source, original keyword, canonical level, actor, applicability,
categories, owner, enforcement, outcome summary, and cross-RFC relationships.
Every frozen source part must also map to a reviewed live manifest entry, and
the reviewed manifest must exactly reconcile the normative-reference set, the
standards-track-update set, and every erratum locator/status/treatment tuple.
Omissions, mutations, and extra entries in those domains fail promotion. The
only grouped surrogate allowed for the legacy unanchored front/back matter is
a reviewed document entry whose Notes explicitly enumerates each stable
source-part ID it covers.

## Coverage evidence remains exact

The JSON contracts do not duplicate mutable implementation evidence. Coverage
is asserted only by a live requirement card in the corresponding Markdown RFC
record. Existing structural checks require every `partial` or `complete` card
to use active, category-correct public API, implementation, and test line
locators. Fixture claims must be paired with the exact test line that consumes
the fixture. Planned links, broad paths, missing lines, moved lines, and stale
fixture consumers fail closed.

This separation lets the inventory denominator remain stable while code and
test evidence changes normally. The generated closure request digests both
layers, so any change to either layer requires fresh review.

## Exact-commit closure protocol

After the implementation commit exists and the covered files are committed,
generate its canonical request:

```bash
python3 scripts/check_rfc_traceability.py \
  --emit-closure-request \
  --implementation-commit "$(git rev-parse HEAD)"
```

The SHA must resolve to a real commit and exactly equal repository `HEAD`.
Every covered working file is byte-compared directly with its
`<implementation-commit>:<path>` blob before request construction; Git status
and index flags are not trusted. Nonexistent or stale SHAs, ordinary dirty
files, and changes hidden with `assume-unchanged` or `skip-worktree` are
rejected with stable diagnostics before any request is emitted. The request
contains the full implementation SHA, the candidate affected-RFC set, each
inventory-contract digest and stage, each RFC-record digest and inventory
stage, the required review kinds, an explicit request phase, and a
domain-separated canonical SHA-256 over the request.

Candidate contracts still generate a `pre-closure` request so humans can
compare the exact candidate content. That request is never receipt-eligible.
The phase becomes `closure` only when every contract is `reviewed`, contains a
valid non-empty human completion denominator, and its live record is `reviewed`
or `complete`. Receipt verification independently rechecks these conditions
and fails closed even when all four review objects are syntactically accepted.

A closure receipt wraps that unchanged request and supplies one accepted entry
for each of these human gates:

| Review kind | Human decision |
|---|---|
| `affected-rfc` | Confirm the request's exact RFC 7643/RFC 7644 candidate set; any additional RFC stops closure until its contract and record are added and the request is regenerated |
| `code-security-api` | Independently review implementation, security boundaries, API compatibility, and evidence validity |
| `standards-spec` | Independently compare the catalogs and claims with the controlling RFC text, errata, updates, and normative references |
| `final-normative` | Perform the final literal normative review and accept or reject closure |

Every review entry records a canonical stable `reviewer_id`, strict UTC
timestamp, accepted verdict, exact implementation SHA, and canonical request
digest. The checker requires stored IDs to already be in `strip().casefold()`
form and rejects equal normalized IDs for code/security/API and standards/spec
reviews. This detects spelling, case, and surrounding-whitespace aliases; it
does not authenticate an account or prove two real people are independent.
The retained review system owns that authentication and the human independence
decision.

Receipt JSON is parsed with duplicate-key rejection at every object depth.
Each review kind has an exact field set: only `affected-rfc` carries
`affected_rfcs`; missing, duplicate, or unknown review fields are rejected.

`affected_rfcs` must be the exact ordered request candidate set of unique,
positive, non-Boolean integers. An additional RFC is a hard stop, not an
accepted extension: first add all of its contract and record evidence to
request generation, then commit and regenerate. Malformed arrays fail with
deterministic validation errors. Validate a retained receipt with:

```bash
python3 scripts/check_rfc_traceability.py \
  --verify-closure-receipt path/to/receipt.json \
  --implementation-commit "$(git rev-parse HEAD)"
```

The checker can confirm shape, normalized stable-ID inequality, exact commit
binding, covered-path cleanliness, and freshness. It cannot authenticate a
reviewer, prove real-person independence, create an acceptance verdict,
identify the affected RFCs, decide semantic completeness, or perform the final
normative review.

## Alternatives for the maintainer decision

1. **Declarative contracts plus external receipt (this prototype).** Small
   Python code validates reviewable JSON catalogs. Exact-commit binding is
   possible without a self-referential commit, and catalog diffs remain human
   readable.
2. **Hard-code both inventories in Python.** This needs no new file format, but
   makes hundreds of data rows look like checker logic, encourages duplicated
   test oracles, and makes semantic review unnecessarily difficult. The prior
   RFC 7643-only shape demonstrated this cost.
3. **Store only prerequisite and record digests.** This is smaller, but a
   reviewer cannot inspect a meaningful catalog diff and the checker cannot
   point to the missing source part or erratum. It is too opaque for omission
   resistance.
4. **Check the final receipt into the implementation commit.** This appears
   convenient but cannot truthfully bind to its own final commit SHA. It would
   require a follow-up attestation commit and a clearly defined two-commit
   closure protocol.

Human decisions still required are whether to accept the declarative contract
as the long-term source of denominator truth, whether the review system is the
canonical home for receipts, whether issues 49 and 50 contain semantically
complete inventories, and whether the human affected-RFC set extends beyond
RFC 7643 and RFC 7644. This prototype does not answer those questions on the
maintainer's behalf.
