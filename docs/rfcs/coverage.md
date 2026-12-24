# SCIM RFC Coverage

This is the cross-RFC audit dashboard. It summarizes the canonical records in
this directory; the public capability summary remains the
[support matrix](../support-matrix.md).

| RFC | Role | Current implementation view | Normative inventory | Errata review | Independent review | Requirements | Percentage |
|---|---|---|---|---|---|---|---|
| [RFC 7642](rfc7642.md) | Informational concepts and requirements | `partial` | `candidate` | `in-progress` | `not-started` | unavailable | unavailable |
| [RFC 7643](rfc7643.md) | Core schema | `partial` | `candidate` | `in-progress` | `not-started` | unavailable | unavailable |
| [RFC 7644](rfc7644.md) | Protocol | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |
| [RFC 9865](rfc9865.md) | Cursor pagination extension | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |
| [RFC 9944](rfc9944.md) | Device schema extensions | `missing` | `candidate` | `in-progress` | `not-started` | unavailable | unavailable |
| [RFC 9967](rfc9967.md) | Security Event Token profile | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |

## Source freshness

Last catalog comparison on **2026-12-23** against the
[RFC Editor export](https://www.rfc-editor.org/errata.json). The
[IETF working group](https://datatracker.ietf.org/wg/scim/documents/)
lists the six published RFCs above. RFCs 9865 and 9967 update both 7643 and
7644. Recheck their discovery requirements when a capability changes.

| Record | Change since 2026-07-16 | Effect |
| --- | --- | --- |
| [7643](rfc7643.md#source-rfc7643-069) | 8924 moved to Held for Document Update. Reports 9190, 9292, and 9293 arrived. | Review attribute names, password matching, and membership references. The base grammar stays unchanged. |
| [7644](rfc7644.md#source-rfc7644-020) | Reports 9309 and 9310 arrived. | Check filter examples in search and Bulk. |
| [9865](rfc9865.md#source-rfc9865-002) | Report 9171 arrived. | Check the quoted key in the cursor example. |

The other ID sets and statuses matched. A catalog comparison does not complete
semantic review. All six inventories still need independent review. Until then,
requirement counts and percentages remain unavailable.

Before a release, or when resuming or signing a review, compare every
[source catalog](README.md#source-catalogs) with the official files. Run these
commands from the repository root:

```sh
official=$(mktemp -d) &&
  curl -fsSL --remote-name-all --output-dir "$official" \
    "https://www.rfc-editor.org/rfc/rfc{7642,7643,7644,9865,9944,9967}.{txt,json}" \
    https://www.rfc-editor.org/errata.json &&
  python3 scripts/rfc_sources.py "$official"
```

Investigate each difference on the official page. Then add `--write` to update
the catalogs. Update the affected manifests and the comparison date in the same
pull request. Apply the [treatment rules](README.md#inventory-and-source-manifest-stages).
Keep the previous date if retrieval or comparison fails. A changed catalog
invalidates the signature of a closed record.

## Completion gates

| Gate | Automated? | Required evidence |
|---|---|---|
| Six published SCIM RFC records exist and use the standard metadata | Yes | `scripts/check_rfc_traceability.py` |
| Local documentation and evidence links resolve | Yes | Structural checker |
| Every source part, reference, update, and erratum has an entry before closing | Yes | Source catalogs and `--gaps` |
| Every uppercase BCP 14 keyword has a card or reasoned exclusion before closing | Yes | `Source lines` and `Excluded keywords` |
| Every audited candidate has a card or reasoned exclusion before closing | Yes | Candidate list and `Excluded candidates` |
| No unkeyed rule is missing, and every card states its rule correctly | No | Independent review of the literal text |
| The effect of each erratum is right | No | Per-RFC metadata and notes |
| Implemented claims link API, code, tests, and applicable fixtures | Partly | Checker plus human review |
| Adapter/deployment obligations are explicit | Partly | Requirement ownership and boundary review |
| The affected RFC set is right | Partly | Checker minimum plus human confirmation |
| A person signs the inventory and evidence at an exact commit | No | `Independent review: complete` |
| Nothing signed has changed since that commit | Yes | Content digest and audited commit |
| Relevant Rust conformance and all-feature checks pass | Yes | CI and contributor checks |

The structural checker prevents drift. It cannot understand RFC semantics or
certify interoperability.
