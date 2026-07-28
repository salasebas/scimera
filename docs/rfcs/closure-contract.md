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
  provenance from issues 49 and 50.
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
| RFC 7643 | 57 | 18 | 2 | 122 | 40 total: 16 verified, 12 held for document update, 7 reported, 5 rejected |
| RFC 7644 | 64 | 17 | 2 | 294 | 18 total: 5 verified, 6 held for document update, 7 reported, 0 rejected |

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

The catalogs have stage `candidate`. Only a human can decide that every source
part and normative statement is present and semantically correct, then change
the stage to `reviewed`. The checker deliberately rejects use of a candidate
catalog to self-certify a complete inventory.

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

After the implementation commit exists, generate its canonical request:

```bash
python3 scripts/check_rfc_traceability.py \
  --emit-closure-request \
  --implementation-commit "$(git rev-parse HEAD)"
```

The request contains the full implementation SHA, the candidate affected-RFC
set, each inventory-contract digest, each RFC-record digest, the required
review kinds, and a domain-separated canonical SHA-256 over the request.

A closure receipt wraps that unchanged request and supplies one accepted entry
for each of these human gates:

| Review kind | Human decision |
|---|---|
| `affected-rfc` | Confirm RFC 7643 and RFC 7644 are the complete affected set, or name every additional affected RFC before closure |
| `code-security-api` | Independently review implementation, security boundaries, API compatibility, and evidence validity |
| `standards-spec` | Independently compare the catalogs and claims with the controlling RFC text, errata, updates, and normative references |
| `final-normative` | Perform the final literal normative review and accept or reject closure |

Every review entry records a non-placeholder reviewer, strict UTC timestamp,
accepted verdict, exact implementation SHA, and canonical request digest. The
code/security/API and standards/spec reviewers must be different people. The
affected-RFC review must explicitly contain RFC 7643 and RFC 7644 and may add
others; automation cannot choose the set. Validate a retained receipt with:

```bash
python3 scripts/check_rfc_traceability.py \
  --verify-closure-receipt path/to/receipt.json \
  --implementation-commit "$(git rev-parse HEAD)"
```

The checker can confirm shape, identities, independence, exact commit binding,
and freshness. It cannot create an acceptance verdict, identify the affected
RFCs, decide semantic completeness, or perform the final normative review.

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
