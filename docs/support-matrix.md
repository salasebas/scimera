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

## Status

| Status | Meaning |
| --- | --- |
| ✅ Supported | Works, has tests, and has no known gap |
| 🟡 Partial | Works with the limits listed next to it |
| ❌ Not supported | Scimera does not do it |
| 🔧 Your service | Outside the crate. Your code or your deployment does it |

These pages list what we know. They do not claim full conformance, and a rule
nobody checked can be missing. If you find a gap, open an issue.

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
