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

Before release or when resuming review, run from the repository root:

```sh
snapshot=$(mktemp) &&
  curl -fsSL https://www.rfc-editor.org/errata.json -o "$snapshot" &&
  python3 scripts/check_errata.py "$snapshot"
```

Investigate each difference on the official erratum page. Update the
[offline catalog](../../scripts/check_rfc_traceability.py), affected manifests,
tests, and comparison date together. Apply the [treatment rules](README.md#inventory-and-source-manifest-stages).
Keep the previous date if retrieval or comparison fails. Audit sign-off remains
bound to the reviewed implementation commit and digest.

## Completion gates

| Gate | Automated? | Required evidence |
|---|---|---|
| Six published SCIM RFC records exist and use the standard metadata | Yes | `scripts/check_rfc_traceability.py` |
| Local documentation and evidence links resolve | Yes | Structural checker |
| Every normative statement has a stable card or reviewed exclusion | No | Completed per-RFC inventory |
| Errata have been reviewed and dispositioned | No | Per-RFC metadata and notes |
| Implemented claims link API, code, tests, and applicable fixtures | Partly | Checker plus human review |
| Adapter/deployment obligations are explicit | Partly | Requirement ownership and boundary review |
| A second reviewer compares the inventory with the source | No | `Independent review: complete` |
| Relevant Rust conformance and all-feature checks pass | Yes | CI and contributor checks |

The structural checker prevents drift. It cannot understand RFC semantics or
certify interoperability.
