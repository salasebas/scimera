# Support Matrix

This matrix summarizes what `scim-rs` currently supports and where callers must
provide service-specific behavior. It is a public summary of the evidence in
[Standards Traceability](standards-traceability.md),
[scim_v2 Parity](scim-v2-parity.md),
[Vendor Flow Validation](vendor-flow-validation.md), and
[Dependency Policy](dependency-policy.md).

`scim-rs` is a SCIM protocol engine. It is not a SCIM server, storage layer,
authorization system, route framework, tenant model, queue, JWT/SET delivery
implementation, or provider-approved integration.

## Implemented Protocol Support

| Area | Current support | Evidence | Boundary |
|---|---|---|---|
| Core resources and discovery | User, Group, EnterpriseUser, Schema, ResourceType, ServiceProviderConfig, ListResponse, SearchRequest, ErrorResponse, PatchRequest, BulkRequest, and BulkResponse protocol shapes | [Standards Traceability](standards-traceability.md), [Feature Matrix](feature-matrix.md) | Runtime endpoint URLs, mounted routes, and advertised deployment capabilities are adapter-owned |
| Schema registry and validation | Standard SCIM v2 schemas, ResourceType metadata, required attributes, extension handling, canonical values, binary/date values, primary uniqueness, mutability, and operation-aware returned/writeOnly checks | [Standards Traceability](standards-traceability.md), [Validation Semantics](validation-semantics.md) | Global uniqueness, tenant isolation, authorization, and storage-backed referential integrity are adapter-owned |
| Filters, projection, sorting, and search DTOs | RFC-shaped filter parsing/evaluation, neutral query compilation, projection parsing/application, sorting, SearchRequest/ListQuery parsing, and ListResponse validation | [Filter Semantics](filter-semantics.md), [Projection Semantics](projection-semantics.md), [Search Semantics](search-semantics.md) | Database search, query pushdown, result authorization, and backend result windows are adapter-owned |
| Cursor pagination DTOs | RFC 9865 cursor request/response fields, cursor/index validation, cursor error types, and ServiceProviderConfig advertisement helpers | [Standards Traceability](standards-traceability.md), [Search Semantics](search-semantics.md) | Cursor creation, signing, lookup, expiration, invalidation, confidentiality, and stable backend ordering are adapter-owned |
| PATCH | PatchOp message validation, path parsing, schema-aware JSON and typed appliers, primary normalization, extension writes, and rollback on failed multi-operation PATCH requests | [PATCH Semantics](patch-semantics.md), [scim_v2 Parity](scim-v2-parity.md) | Storage transactions, concurrency control, persistence, and authorization around PATCH are adapter-owned |
| Bulk | Bulk request/response validation, `bulkId:` dependency planning, cycle rejection, payload limits, and `failOnErrors` response limiting | [Standards Traceability](standards-traceability.md), [Feature Matrix](feature-matrix.md) | Bulk operation execution, retries, durable queues, async jobs, and transaction isolation are adapter-owned |
| ETags and HTTP-neutral metadata | ETag parsing/formatting, conditional request evaluation, SCIM media-type helpers, and async response metadata when optional features are enabled | [Standards Traceability](standards-traceability.md), [Search Semantics](search-semantics.md) | Persisting versions, choosing validators, response construction, status selection, and framework integration are adapter-owned |
| RFC 9967 decoded event support | Decoded Security Event claim and event payload DTOs, security event capability metadata, and optional async HTTP metadata helpers | [Standards Traceability](standards-traceability.md), [SCIM v2 Scope](scim-v2-scope.md) | JWT/JWS signing, verification, encryption, SET delivery, streams, event persistence, recovery, and event authorization are adapter-owned |

## Optional Feature Support

| Feature | Current support | Boundary |
|---|---|---|
| Default features | The default feature set is empty (`default = []`) | Compatibility profiles remain part of the core API and are not feature-gated |
| `http` | Enables HTTP-neutral helpers through the optional `http` crate, including request target parsing, media-type helpers, status/header values, conditional ETag helpers, and RFC 9967 async metadata | Does not mount routes, extract bodies, authenticate users, execute async work, or integrate with a web framework |
| `testkit` | Exposes conformance corpus case metadata for fixture runners | Does not provide a hosted test service or provider conformance program |
| `json-schema` | Exports dependency-free JSON Schema Draft 2020-12 values from SCIM schema metadata | JSON Schema output is tooling metadata; SCIM registry validation remains the source of truth |

## Adapter-Owned Responsibilities

The service or adapter using `scim-rs` owns:

- Authentication, authorization, bearer-token handling, anonymous-request
  policy, `/Me` subject resolution, and per-attribute access control.
- Tenant association, tenant isolation, resource identifier scoping, and
  tenancy-aware uniqueness.
- Storage, persistence, global uniqueness checks, referential integrity, durable
  version history, and conflict handling.
- Route mounting, framework integration, request body extraction, response
  construction, status-code selection, and deployment-specific URLs.
- Search execution, database query pushdown, result authorization, and backend
  pagination windows.
- Cursor token generation, storage, signing, expiration, invalidation,
  confidentiality, authorization continuity, and forged-cursor detection.
- Bulk execution, async jobs, queues, polling endpoints, retries, backpressure,
  rate limiting, and transaction isolation.
- JWT/JWS handling, SET signing, verification, encryption, delivery, stream
  registration, event persistence, event recovery, and SET authorization.
- Deployment hardening, audit logging, TLS configuration, abuse prevention,
  privacy filtering, provider onboarding, and marketplace/gallery publication.

## Vendor Compatibility Status

Vendor support means opt-in compatibility normalization and fixture-backed
coverage. It does not mean live tenant interoperability, provider approval,
marketplace publication, or provider conformance review.

| Provider | Current support | Real-flow status |
|---|---|---|
| Microsoft Entra | Fixture-backed `MicrosoftEntra` normalization for null multi-valued arrays, string `primary` coercion, and documented PATCH replace variants | Create, update, deactivate/delete, group membership, gallery publication, and provider approval are not validated |
| Okta | RFC-shaped User, Group, and group-membership PATCH fixtures; `Okta` profile is currently a no-op normalizer | Live create, update, deactivate/delete, group membership, catalog publication, and provider approval are not validated |
| OneLogin | RFC-shaped custom user field and group-membership fixtures; `OneLogin` profile is currently a no-op normalizer | Live flows, marketplace publication, and provider approval are not validated |
| Google Workspace | `GoogleWorkspace` profile is a documented no-op; no source-backed payload deviation is encoded | Live flows, marketplace publication, and provider approval are not validated |
| JumpCloud | Copied JumpCloud-shaped fixtures exercise null multi-valued array normalization through `CompatibilityProfile::Custom(_)` | There is no first-class JumpCloud profile, and live flows or catalog status are not validated |

See [Vendor Flow Validation](vendor-flow-validation.md) and
[Compatibility Semantics](compatibility-semantics.md) before making provider
support claims.

## Standards Traceability Status

| Standard | Current status | Boundary or gap |
|---|---|---|
| RFC 7642 | SCIM concepts are represented through protocol resource and message shapes | End-to-end provisioning workflows and deployment security controls are adapter-owned |
| RFC 7643 | Core User, Group, EnterpriseUser, discovery schemas, metadata, and representative fixtures are implemented and tested | Password policy, lifecycle policy, global uniqueness, and persistence are adapter-owned |
| RFC 7644 | Protocol helpers cover request/message shapes, filters, search, ListResponse, PATCH, Bulk, errors, media type helpers, ETags, and discovery payloads | Authentication, authorization, routing, storage, tenancy, and protocol security operations are adapter-owned |
| RFC 9865 | Cursor request/response DTOs, validation, ServiceProviderConfig advertisement, and cursor error types are implemented | Cursor storage, expiration, invalidation, confidentiality, authorization continuity, and stable backend ordering are adapter-owned |
| RFC 9967 | Decoded claim/event payload DTOs, ServiceProviderConfig metadata, and async response metadata helpers are implemented | JWT/JWS handling, SET transport, streams, event storage, event recovery, and privacy filtering are adapter-owned |
| RFC 9944 | Device and EndpointApp schemas are not bundled | Device support needs a separate implementation plan, fixtures, tests, and threat-model review |

This matrix is not a vendor conformance or standards certification claim. Future
public compliance claims should update [Standards Traceability](standards-traceability.md)
with matching code and test evidence.

## Not Implemented

- A complete application server, hosted service, router, storage adapter,
  database layer, auth layer, tenant model, or provisioning workflow engine.
- Provider approval, marketplace/gallery publication, or live vendor tenant
  validation for Microsoft Entra, Okta, OneLogin, Google Workspace, or
  JumpCloud.
- RFC 9944 Device, EndpointApp, BLE, DPP, Ethernet MAB, FIDO Device Onboard,
  Zigbee, or EndpointApps extension schemas.
- JWT/JWS signing, verification, encryption, SET push or poll delivery, stream
  registration, event persistence, event recovery, or SET authorization.
- Cursor token generation, storage, signing, expiration, invalidation,
  confidentiality, forged-cursor detection, or backend cursor execution.
- Bulk operation execution, durable queues, retries, polling endpoints, async
  job workers, or storage transaction isolation.
- Deployment hardening such as TLS configuration, audit logging, rate limiting,
  abuse prevention, privacy filtering, or incident response process.
- `no_std` support or feature flags that change the default validation
  strictness.
