# RFC support

Scimera handles SCIM data and rules in memory. Your service handles HTTP,
login, permissions, and storage. Pick an RFC to see each feature.

| RFC | What it covers | Status |
| --- | --- | --- |
| [7643](support/rfc7643.md) | Users, groups, schemas, and validation | 🟡 Partial |
| [7644](support/rfc7644.md) | Requests, search, PATCH, and Bulk | 🟡 Partial |
| [9865](support/rfc9865.md) | Cursor pagination | 🟡 Partial |
| [9967](support/rfc9967.md) | Security events | 🟡 Partial |
| [9944](https://www.rfc-editor.org/rfc/rfc9944.html) | Devices ([open design questions](adr/README.md#rfc-9944-proposals)) | ❌ Not supported |

[RFC 7642](https://www.rfc-editor.org/rfc/rfc7642.html) defines the terms and
use cases. It has nothing to implement on its own.

[RFC 7231 §§3.1.1 and 5.3](https://www.rfc-editor.org/rfc/rfc7231.html#section-5.3.2)
define the HTTP media type and preference rules that RFC 7644 §3.8 uses.

[RFC 7613 §§3 and 4](https://www.rfc-editor.org/rfc/rfc7613.html#section-3) and
[RFC 7564](https://www.rfc-editor.org/rfc/rfc7564.html) define the username and
password preparation that RFC 7644 §5 requires.

## Status

| Status | Meaning |
| --- | --- |
| ✅ Supported | Works, has tests, and has no known gap |
| 🟡 Partial | Works with the limits listed next to it |
| ❌ Not supported | Scimera does not do it |
| 🔧 Your service | Outside the crate. Your code or your deployment does it |

These pages list what we know. They do not claim full conformance, and a rule
nobody checked can be missing. If you find a gap, open an issue.

## Local interoperability check

With Rust and [uv](https://docs.astral.sh/uv/) installed, run this command
from the repository root.

```sh
uv run interop/test_server.py
```

The command builds the unpublished Rust adapter, starts an in-memory server
on a free port on `127.0.0.1`, runs [scim2-tester 0.6.6](https://pypi.org/project/scim2-tester/0.6.6/),
and stops the server. Use synthetic data only. The server has no authentication.

With seed `133`, the tester checks discovery, User and Group creation, reads,
replacement, deletion, and PATCH add, remove, and replace. It checks
`attributes` and `excludedAttributes` on individual reads, lists, and root
searches. The run has 337 passing checks and five expected failures.
It does not establish full conformance or test Bulk, filtering, sorting,
pagination, or ETags.

| Checks | Owner and cause |
| --- | --- |
| 2 root searches | Scimera. Including or excluding Group `members` returns 400 when the results also contain a User. See [RFC 7644 §3.4.3, Figures 4 and 5](https://www.rfc-editor.org/rfc/rfc7644#section-3.4.3). |
| 2 Enterprise User writes | Tester limitation. PATCH add and replace put `schemas` inside the extension. [RFC 7643 §4.3](https://www.rfc-editor.org/rfc/rfc7643#section-4.3) defines no such extension attribute. |
| 1 Enterprise User removal | Tester limitation. PATCH remove targets the [extension container](https://www.rfc-editor.org/rfc/rfc7643#section-3.3). [RFC 7644 §3.10](https://www.rfc-editor.org/rfc/rfc7644#section-3.10) describes paths to attributes within it. |

The command fails on new errors or deviations. It also fails if a check in
[`expected_results`](../interop/test_server.py) disappears or changes status,
including when it passes. Review the request and the RFC before updating the list.

## Terms

- **Resource:** a user, a group, or your own type.
- **Schema:** the attributes a resource can have and their rules.
- **Extension:** a schema that adds attributes to a resource.
- **Projection:** choosing which attributes a response includes.
- **Adapter:** your code between Scimera and your web server and database. See
  the [adapter contract](guides/adapter-and-deployment-contract.md).

## Builds and providers

[Scimera](../Cargo.toml) has empty defaults. The [scim-rs facade](../crates/scim-rs/Cargo.toml)
also enables its historical no-op `serde` feature by default. Both expose
[`http`, `testkit`, and `json-schema`](guides/features.md). JSON Schema
export produces tooling metadata. The [testkit runner](../tests/conformance_corpus.rs)
skips cases with `pending: true`. A filename alone cannot establish coverage.

[Compatibility profiles](guides/compatibility-profiles.md) default to
`StrictRfc`. [Vendor fixtures](../tests/vendor_fixtures.rs) exercise Entra
normalization of null arrays, string primary flags, and PATCH variants.
JumpCloud uses a custom profile. Okta, OneLogin, and Google Workspace
normalizers leave inputs unchanged. No profile establishes live tenant
interoperability, vendor approval, or marketplace listing.
