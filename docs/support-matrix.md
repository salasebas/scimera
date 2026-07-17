# Support Matrix

This matrix summarizes what `scimera` currently supports and where callers must
provide service-specific behavior. It is a public summary of the evidence in
[RFC Traceability](rfcs/README.md), the
[architecture records](architecture/README.md), the
[vendor fixture policy](../fixtures/vendors/README.md), and
[contributor policy](../CONTRIBUTING.md).

`scimera` is a SCIM protocol engine. It is not a SCIM server, storage layer,
authorization system, route framework, tenant model, queue, JWT/SET delivery
implementation, or provider-approved integration.

The [adapter and deployment contract](guides/adapter-and-deployment-contract.md)
separates crate, application, and operator responsibilities and defines the
request preconditions and postconditions that an integration must finish.

## Implemented Protocol Support

| Area | Current support | Evidence | Boundary |
|---|---|---|---|
| Core resources and discovery | User, Group, EnterpriseUser, Schema, ResourceType, ServiceProviderConfig, ListResponse, SearchRequest, ErrorResponse, PatchRequest, BulkRequest, and BulkResponse protocol shapes | [Resource models](guides/resources.md), [schema and validation](guides/schema-validation-and-extensions.md) | Runtime endpoint URLs, mounted routes, and advertised deployment capabilities are adapter-owned |
| Schema registry and validation | Standard SCIM v2 schemas, ResourceType metadata, required attributes, extension handling, canonical values, binary/date values, primary uniqueness, mutability, and operation-aware returned/writeOnly checks | [Schema and validation](guides/schema-validation-and-extensions.md) | Global uniqueness, tenant isolation, authorization, and storage-backed referential integrity are adapter-owned |
| Filters, projection, sorting, and search DTOs | RFC-shaped filter parsing/evaluation, neutral query compilation, projection parsing/application, sorting, SearchRequest/ListQuery parsing, and ListResponse validation | [Filter](guides/filters.md), [projection](guides/projection.md), [search](guides/search-pagination-and-sorting.md) | Database search, query pushdown, result authorization, and backend result windows are adapter-owned |
| Cursor pagination DTOs | RFC 9865 cursor request/response fields, cursor/index validation, cursor error types, and ServiceProviderConfig advertisement helpers | [Search and pagination](guides/search-pagination-and-sorting.md) | Cursor creation, signing, lookup, expiration, invalidation, confidentiality, and stable backend ordering are adapter-owned |
| PATCH | PatchOp message validation, path parsing, schema-aware JSON and typed appliers, primary normalization, extension writes, and rollback on failed multi-operation PATCH requests | [PATCH](guides/patch.md), [reference fixtures](../fixtures/reference/scim_v2/patch_operations/README.md) | Storage transactions, concurrency control, persistence, and authorization around PATCH are adapter-owned |
| Bulk | Bulk request/response validation, `bulkId:` dependency planning, cycle rejection, payload limits, and `failOnErrors` response limiting | [Bulk](guides/bulk.md) | Bulk execution, job semantics, and transaction isolation are adapter-owned; durable queues and operational backpressure are deployment-owned |
| ETags and HTTP-neutral metadata | ETag parsing/formatting, conditional request evaluation, SCIM media-type helpers, and async response metadata when optional features are enabled | [HTTP and ETag](guides/http-and-etag.md) | Persisting versions, choosing validators, response construction, status selection, and framework integration are adapter-owned |
| RFC 9967 decoded event support | Decoded Security Event claim and event payload DTOs, security event capability metadata, and optional async HTTP metadata helpers | [Security events](guides/security-events.md) | Adapters own SET generation and the signing/encryption/verification application workflow, including invocation/orchestration of protected operations, plus trust, authorization, persistence/recovery, and privacy; deployments own key/trust-anchor custody, protected cryptographic facilities, and reliable push/poll transport |

## Optional Feature Support

| Feature | Current support | Boundary |
|---|---|---|
| Default features | The default feature set is empty (`default = []`) | Compatibility profiles remain part of the core API and are not feature-gated |
| `http` | Enables HTTP-neutral helpers through the optional `http` crate, including request target parsing, media-type helpers, status/header values, conditional ETag helpers, and RFC 9967 async metadata | Does not mount routes, extract bodies, authenticate users, execute async work, or integrate with a web framework |
| `testkit` | Exposes conformance corpus case metadata for fixture runners | Does not provide a hosted test service or provider conformance program |
| `json-schema` | Exports dependency-free JSON Schema Draft 2020-12 values from SCIM schema metadata | JSON Schema output is tooling metadata; SCIM registry validation remains the source of truth |

## Integration-Owned Responsibilities

The service or adapter using `scimera` owns application behavior:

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
- Bulk execution, async job semantics, independently authenticated,
  tenant-scoped and authorized polling endpoints, application retries,
  protocol limits, and per-operation transaction isolation with truthful
  per-operation Bulk outcomes.
- Outcome-to-event mapping, SET generation, invocation or orchestration of
  protected signing/encryption/verification, trust decisions before decoded
  claims are used, event authorization, stream registration, durable
  direct/indirect persistence before acknowledgement, recovery workflow, and
  privacy/minimization policy.
- Consent enforcement, privacy filtering, durable minimized audit/outbox
  recording with truthful external-delivery state, provider onboarding, and
  marketplace/gallery publication.

The deployment or operator owns operational controls:

- TLS, peer and proxy trust, certificate lifecycle, secrets, signing-key and
  trust-anchor custody, and protected signing/verification facilities.
- Runtime quotas, rate limiting, concurrency, backpressure, reliable queues and
  push/poll event transport, retry infrastructure, acknowledgement only after
  explicit adapter persistence confirmation, and capacity protection.
- Audit-log protection, retention, access, export, and disposal.
- Cache lifetime policy, jurisdictional and regulatory policy, backup,
  disaster recovery, and incident response.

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

See [Compatibility profiles](guides/compatibility-profiles.md)
and the [vendor fixture policy](../fixtures/vendors/README.md) before making
provider support claims.

## Standards Traceability Status

| Standard | Current status | Boundary or gap |
|---|---|---|
| RFC 7642 | SCIM concepts are represented through protocol resource and message shapes | End-to-end provisioning workflows and deployment security controls follow the [adapter and deployment contract](guides/adapter-and-deployment-contract.md) |
| RFC 7643 | Core User, Group, EnterpriseUser, discovery schemas, metadata, and representative fixtures have substantial support | Attribute-name case handling, reference validation, full metadata parity, lifecycle policy, global uniqueness, persistence, and the literal requirement audit remain incomplete or adapter-owned |
| RFC 7644 | Protocol helpers cover request/message shapes, filters, search, ListResponse, PATCH, Bulk planning, errors, media type helpers, ETags, and discovery payloads | The crate does not execute a CRUD server; routing, authentication, authorization, persistence, version routing, comprehensive Unicode comparison, tenancy, and protocol security operations remain missing or adapter-owned |
| RFC 9865 | Cursor request/response DTOs, ServiceProviderConfig advertisement, validation helpers, and cursor error types have partial support | Known response-shape and capability-validation gaps remain; cursor storage, expiration, confidentiality, authorization continuity, and stable backend ordering are adapter-owned |
| RFC 9967 | Decoded claim/event payload DTOs, ServiceProviderConfig metadata, and async response metadata helpers have partial support | Known path and cross-event invariants remain; adapters own SET generation and protected cryptographic-workflow/trust/persistence/privacy decisions, while deployments own key/trust-anchor custody, protected cryptographic facilities, and reliable push/poll transport |
| RFC 9944 | Device and EndpointApp schemas are not bundled | Device support needs a separate implementation plan, fixtures, tests, and threat-model review |

This matrix is not a vendor conformance or standards certification claim. Future
public compliance claims must update the matching
[per-RFC record](rfcs/README.md) with public API, implementation, test, and
fixture evidence. The [coverage dashboard](rfcs/coverage.md) explains why no
percentage is currently available.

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
- Deployment hardening such as TLS configuration, audit-log protection,
  runtime rate limiting, abuse prevention, privacy controls, or incident
  response process.
- `no_std` support or feature flags that change the default validation
  strictness.
