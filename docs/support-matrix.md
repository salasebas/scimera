# RFC support

Scimera supplies Rust types, validators, and operations on in-memory values.
The [adapter](guides/adapter-and-deployment-contract.md) runs the service.
It authenticates callers, isolates tenants, authorizes access, and commits
writes. Operators manage TLS, secrets, quotas, queues, and log retention.

This page is the only support statement. It lists known behavior and does not
claim full conformance. Each row links the RFC section, tests or code, and the
issues for known gaps.

## RFCs

| RFC | Support |
| --- | --- |
| [7643](https://www.rfc-editor.org/rfc/rfc7643.html) core schema | Partial. See [resources and discovery](#resources-and-discovery). |
| [7644](https://www.rfc-editor.org/rfc/rfc7644.html) protocol | Partial. See [requests](#requests-and-responses) and [search](#search-and-pagination). [#88](https://github.com/salasebas/scimera/issues/88) tracks the known gaps. |
| [9865](https://www.rfc-editor.org/rfc/rfc9865.html) cursor pagination | Partial. See [search and pagination](#search-and-pagination). |
| [9967](https://www.rfc-editor.org/rfc/rfc9967.html) security events | Partial. Decoded payloads only. See [requests and responses](#requests-and-responses). |
| [9944](https://www.rfc-editor.org/rfc/rfc9944.html) device schemas | Not supported. The [design proposals](adr/README.md) are not accepted. |

[RFC 7642](https://www.rfc-editor.org/rfc/rfc7642.html) is informational. It
defines the actors and use cases, and has nothing to implement on its own.

## Resources and discovery

| Operation | RFC | What works | What remains |
| --- | --- | --- | --- |
| Decode a resource | [7643 §3–4](https://www.rfc-editor.org/rfc/rfc7643.html#section-3) | [User, Group, EnterpriseUser](../tests/serde_roundtrip.rs), [AnyResource](../tests/any_resource.rs), typed IDs, and [custom extensions](../tests/schema_registry.rs) | Direct deserialization skips validation. Call it separately. |
| Validate incoming or outgoing values | [7643 §2](https://www.rfc-editor.org/rfc/rfc7643.html#section-2), [7643 §7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7) | [SchemaRegistry](../tests/schema_registry.rs) checks required attributes, types, and extensions. [Operation checks](../tests/validation.rs) include mutability and returned attributes. | Attribute names are case-sensitive in some paths ([#91](https://github.com/salasebas/scimera/issues/91)). Reference values are not checked as URIs or against `referenceTypes` ([#57](https://github.com/salasebas/scimera/issues/57)). Storage enforces uniqueness and referential integrity. |
| Publish discovery | [7643 §5–8](https://www.rfc-editor.org/rfc/rfc7643.html#section-5), [7644 §4](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | [Schema, ResourceType, and ServiceProviderConfig](../tests/rfc_examples.rs) model discovery responses. | [Defaults](../src/v2/schema/service_provider_config.rs) enable PATCH, Bulk, filtering, sorting, and ETags. Set flags and URLs from what you deploy. Descriptions are missing and the RFC schema examples do not parse ([#112](https://github.com/salasebas/scimera/issues/112)). |

## Requests and responses

| Provider operation | RFC | What works | What remains |
| --- | --- | --- | --- |
| Accept a request | [7644 §3.1–3.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1), [7644 §3.8](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8), [7644 §3.11–3.13](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | With `http`, [request helpers](../tests/http_request.rs) parse targets and media types. [ErrorResponse](../tests/error_responses.rs) models errors in core. | Encoded queries, the service root, versioned paths, and `/Me` are misread ([#105](https://github.com/salasebas/scimera/issues/105)). Media types ignore precedence ([#109](https://github.com/salasebas/scimera/issues/109)). Some errors map to the wrong status ([#108](https://github.com/salasebas/scimera/issues/108)). The adapter routes versions, resolves `/Me`, bounds request bodies, and sends responses. |
| Create, retrieve, replace, or delete | [7644 §3.3](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3), [7644 §3.4.1](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.1), [7644 §3.5.1](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1), [7644 §3.6](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | [Validation](../tests/validation.rs) distinguishes create, replace, and response contexts. | No CRUD executor. Create and replace reject read-only input that must be ignored ([#98](https://github.com/salasebas/scimera/issues/98)). Valid write responses can fail strict validation ([#97](https://github.com/salasebas/scimera/issues/97)). |
| Apply a PATCH | [7644 §3.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | [Scim::patch](guides/patch.md) applies JSON and [typed changes](../tests/patch_typed.rs). See [rollback](#patch-rollback). | Replace can delete values it should keep ([#99](https://github.com/salasebas/scimera/issues/99)). Remove accepts required attributes ([#100](https://github.com/salasebas/scimera/issues/100)). Repeating an add appends a duplicate, and a typed change can clear the in-memory password ([#101](https://github.com/salasebas/scimera/issues/101)). Some paths write to the wrong place ([#91](https://github.com/salasebas/scimera/issues/91)) or return a server error ([#102](https://github.com/salasebas/scimera/issues/102)). Authorization, concurrent writes, and durable transactions belong to the adapter. |
| Run Bulk | [7644 §3.7](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | [Scim::bulk](../tests/bulk.rs) checks payload and operation limits, orders dependencies, and rejects cycles. It handles `failOnErrors` and builds the response. | The RFC requires an attempt to resolve cycles ([#103](https://github.com/salasebas/scimera/issues/103)). One bad operation rejects the batch ([#104](https://github.com/salasebas/scimera/issues/104)). The adapter executes operations and substitutes ids. |
| Check versions | [7644 §3.14](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | Core [ETag](../tests/etag.rs) parses validators. With `http`, [conditional helpers](../tests/http_conditional.rs) evaluate headers. | Tags with commas fail, and weak tags never satisfy `If-Match` ([#110](https://github.com/salasebas/scimera/issues/110)). The adapter persists versions and commits a write only if its precondition still holds. |
| Consume decoded events | [9967](https://www.rfc-editor.org/rfc/rfc9967.html) | [SecurityEventClaims](../tests/security_event.rs) handles decoded payloads. With `http`, [async helpers](../src/v2/http/async_request.rs) handle response metadata. | `Prefer` parsing has gaps ([#113](https://github.com/salasebas/scimera/issues/113)). `sub_id.uri` is only checked as non-empty. Notice paths, conflicting events, and async error bodies are not checked. [Fixtures](../fixtures/rfc9967) cover some event types. Token protection, trust, delivery, recovery, and job execution are external. |

### PATCH rollback

[RFC 7644 §3.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2)
requires atomic application. The [PATCH applier](../src/v2/patch/apply.rs)
replaces the target only after all operations and any configured validation succeed.

- With the standard registry, a [failed write to meta.created](../tests/patch_schema_extensions.rs)
  leaves the original display name intact.
- With `schema_free::apply_patch`, a [missing removal target](../fixtures/conformance/patch_rollback_after_failure.json)
  leaves the original value intact. The [testkit runner](../tests/conformance_corpus.rs)
  checks this case without schema validation.

Neither path rolls back external database writes.

## Search and pagination

| Operation | RFC | What works | What remains |
| --- | --- | --- | --- |
| Read GET or POST search input | [7644 §3.4.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2), [7644 §3.4.3](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | [Scim::query and Scim::search](../tests/list_query.rs) handle filters, paging, and sorting. | The HTTP helper does not decode queries ([#105](https://github.com/salasebas/scimera/issues/105)). The adapter detects sensitive filters and runs the query. |
| Filter results | [7644 §3.4.2.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | [Parse](../tests/filter_parser.rs), [evaluate](../tests/filter_evaluator.rs), or [map expressions](../tests/query_mapping.rs). | Null, presence, large integers, and dates compare incorrectly ([#93](https://github.com/salasebas/scimera/issues/93)). With a registry, a query across resource types fails when one type does not define the path ([#92](https://github.com/salasebas/scimera/issues/92)). Non-ASCII text needs preparation ([#95](https://github.com/salasebas/scimera/issues/95)). |
| Select or order attributes | [7644 §3.4.2.3](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3), [7644 §3.9](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | [Projection](../tests/projection.rs) covers requested and excluded paths. [Protected output](../tests/sensitive_output.rs) covers `password` and `writeOnly` removal. [Sorting](../tests/sorting.rs) orders local values. | Names with `$`, such as `$ref`, fail ([#96](https://github.com/salasebas/scimera/issues/96)). Mixed resource types can fail ([#92](https://github.com/salasebas/scimera/issues/92)). Without a schema, projection protects only `password`. Authorize attributes before projection. The adapter owns stable backend order and result windows. |
| Request a cursor page | [9865 §2](https://www.rfc-editor.org/rfc/rfc9865.html#section-2) | [Query tests](../tests/list_query.rs) cover an empty initial cursor and conflicts with `startIndex`. | The client preserves query context. The service creates and secures cursors, tracks expiry, and rechecks authorization. |
| Produce a page | [7644 §3.4.2.4](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4), [9865 §2](https://www.rfc-editor.org/rfc/rfc9865.html#section-2) | [Query::index_response](../src/v2/search/query.rs) builds the response. [ListResponse::validate](../tests/list_query.rs) checks counts and cursor syntax. | Pages over 200 resources and a valid last cursor page are rejected ([#106](https://github.com/salasebas/scimera/issues/106)). A first-page `previousCursor` is rejected only when `startIndex` is 1. Without an index, the caller must supply page context. |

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
