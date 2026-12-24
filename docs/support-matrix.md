# SCIM support by operation

Scimera supplies Rust types, validators, and operations on in-memory values.
The [adapter](guides/adapter-and-deployment-contract.md) runs the service.
It authenticates callers, isolates tenants, authorizes access, and commits
writes. Operators manage TLS, secrets, quotas, queues, and log retention.

Each row names what the caller gets on a specific path. Follow the RFC link
for open rules and the test link for executable examples. The
[audit dashboard](rfcs/coverage.md) tracks independent review separately.

## Resources and discovery

| Operation | What works | What remains |
| --- | --- | --- |
| Decode a resource | [User, Group, EnterpriseUser](../tests/serde_roundtrip.rs), [AnyResource](../tests/any_resource.rs), typed IDs, and [custom extensions](../tests/extension_registry.rs) | Call validation separately. The application coordinates [provisioning workflows](rfcs/rfc7642.md). |
| Validate incoming or outgoing values | [SchemaRegistry](../tests/schema_registry.rs) checks required attributes, types, and extensions. [Operation checks](../tests/validation.rs) include mutability and returned attributes. | [RFC 7643](rfcs/rfc7643.md) has gaps in attribute identity, references, and metadata. Storage enforces global uniqueness and referential integrity. |
| Publish discovery | [Schema, ResourceType, and ServiceProviderConfig](../tests/rfc_examples.rs) model discovery responses. | [Defaults](../src/v2/schema/service_provider_config.rs#L529-L545) enable PATCH, Bulk, filtering, sorting, and ETags. Set flags and URLs from real deployment capabilities before publishing. `dateTime` appears as `datetime` ([#111](https://github.com/salasebas/scimera/issues/111)). |
| Provision devices | [RFC 9944](rfcs/rfc9944.md) has design records and [pending inputs](../fixtures/conformance/rfc9944_device_minimal_pending.json). | Device, EndpointApp, and device extension schemas are unavailable. |

## Requests and responses

| Provider operation | What works | What remains |
| --- | --- | --- |
| Accept a request | With `http`, [request helpers](../tests/http_request.rs) parse targets and media types. [ErrorResponse](../tests/error_responses.rs) models errors in core. | The adapter routes versions, resolves `/Me`, bounds request bodies, and sends responses. |
| Create, retrieve, replace, or delete | [Validation](../tests/validation.rs) distinguishes create, replace, and response contexts. | No CRUD executor. Some read-only inputs are rejected on create or replace. See the [protocol gaps](rfcs/rfc7644.md#current-section-level-evidence). |
| Apply a PATCH | [PatchApplier](guides/patch.md) applies JSON and [typed changes](../tests/patch_typed.rs). See [rollback](#patch-rollback). | Add, remove, and replace have [open gaps](rfcs/rfc7644.md#current-section-level-evidence). Authorization, concurrent writes, and durable transactions belong to the adapter. |
| Plan Bulk | [BulkPlanner](../tests/bulk.rs) orders dependencies and rejects cycles. Helpers check limits and handle `failOnErrors`. | The RFC requires an attempt to resolve cycles. The adapter executes operations, substitutes ids, and enforces raw byte limits. See [#103](https://github.com/salasebas/scimera/issues/103) and [#104](https://github.com/salasebas/scimera/issues/104). |
| Check versions | Core [ETag](../tests/etag.rs) parses validators. With `http`, [conditional helpers](../tests/http_conditional.rs) evaluate headers. | The adapter persists versions and commits a write only if its precondition still holds. |
| Consume decoded events | [SecurityEventClaims](../tests/security_event.rs) handles decoded payloads. With `http`, [async helpers](../src/v2/http/async_request.rs) handle response metadata. | [RFC 9967](rfcs/rfc9967.md) path and cross-event checks remain partial. Token protection, trust, delivery, recovery, and job execution are external. |

### PATCH rollback

[RFC 7644 §3.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2)
requires atomic application. The [JSON applier](../src/v2/patch/json_applier.rs#L36-L53)
replaces the target only after all operations and any configured validation succeed.

- With the standard registry, a [failed write to meta.created](../tests/patch_schema_extensions.rs#L452-L489)
  leaves the original display name intact.
- With `PatchApplier::schema_free()`, a [missing removal target](../fixtures/conformance/patch_rollback_after_failure.json)
  leaves the original value intact. The [testkit runner](../tests/conformance_corpus.rs#L218-L243)
  checks this case without schema validation.

Neither path rolls back external database writes.

## Search and pagination

| Operation | What works | What remains |
| --- | --- | --- |
| Read GET or POST search input | [ListQuery and SearchRequest](../tests/list_query.rs) handle filters, paging, and sorting. | The HTTP helper does not decode queries ([#105](https://github.com/salasebas/scimera/issues/105)). The adapter detects sensitive filters and runs the query. |
| Filter results | [Parse](../tests/filter_parser.rs), [evaluate](../tests/filter_evaluator.rs), or [map expressions](../tests/query_mapping.rs). | With a registry, a query across resource types fails when one type does not define the path ([#92](https://github.com/salasebas/scimera/issues/92)). Comparison has [known limits](rfcs/rfc7644.md), including non-ASCII text ([#95](https://github.com/salasebas/scimera/issues/95)). |
| Select or order attributes | [Projection](../tests/projection.rs) covers requested and excluded paths. [Protected output](../tests/sensitive_output.rs) covers `password` and `writeOnly` removal. [Sorting](../tests/sorting.rs) orders local values. | Authorize attributes before projection. The adapter owns stable backend order and result windows. |
| Request a cursor page | [Query tests](../tests/list_query.rs#L109-L155) cover an empty initial cursor and conflicts with `startIndex`. | The client preserves query context. The service secures cursors, tracks expiry, and rechecks authorization. |
| Produce a page | [ListResponse](../src/v2/search/list_response.rs#L70-L103) checks counts and cursor syntax. | [RFC 9865 §2](https://www.rfc-editor.org/rfc/rfc9865.html#section-2) forbids first-page `previousCursor`. The guard checks `start_index == Some(1)`. Without an index, the caller must supply page context. See [final-page and discovery gaps](rfcs/rfc9865.md). |

## Builds and providers

[Scimera](../Cargo.toml) has empty defaults. The [scim-rs facade](../crates/scim-rs/Cargo.toml)
also enables its historical no-op `serde` feature by default. Both expose
[`http`, `testkit`, and `json-schema`](guides/features.md). JSON Schema
export produces tooling metadata. The [testkit runner](../tests/conformance_corpus.rs#L58-L72)
skips cases with `pending: true`. A filename alone cannot establish coverage.

[Compatibility profiles](guides/compatibility-profiles.md) default to
`StrictRfc`. [Vendor fixtures](../tests/vendor_fixtures.rs) exercise Entra
normalization of null arrays, string primary flags, and PATCH variants.
JumpCloud uses a custom profile. Okta, OneLogin, and Google Workspace
normalizers leave inputs unchanged. No profile establishes live tenant
interoperability, vendor approval, or marketplace listing.
