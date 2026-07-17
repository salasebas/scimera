# Adapter and deployment contract

> **Purpose and ownership:** `scimera` owns framework-neutral SCIM protocol
> types and transformations; adapters own application decisions and execution,
> while deployments own operational trust, protection, and reliability.

`scimera` is a protocol engine, not a request handler or security boundary.
This guide defines the contract an integration must finish without prescribing
a web framework, authentication scheme, storage system, consent model, cache
duration, retention period, or jurisdictional policy.

## Quickstart

Before exposing a SCIM operation, an integrator can use this contract
checklist:

1. Bound and decode the framework request into the crate's protocol contract.
2. Establish caller context by authenticating credentials when required or
   applying an explicit, bounded anonymous-request policy; resolve the tenant
   and authorize the operation, resource, attributes, and query before any
   stateful work.
3. Resolve applicable consent and privacy policy.
4. Supply the intended schema registry, resource type, policies, limits,
   current state, and version to a validating or strict crate entry point.
5. Validate the result before atomically persisting it with the required
   uniqueness and version checks.
6. Emit a safe audit event, then construct the framework response from the
   validated and committed outcome.
7. Operate the integration behind protected transport, managed secrets,
   runtime quotas, protected logs, and reliable delivery infrastructure.

Passing crate validation proves only the checked protocol properties. It does
not prove authentication, authorization, tenant isolation, consent, durable
atomicity, transport protection, or regulatory compliance.

## Main types

This conceptual contract introduces no Rust type, trait, or API. Integrators
compose the existing operation-specific and domain types documented below.

| Existing surface | Contract role | Domain guide |
|---|---|---|
| Resource and message types such as `User`, `Group`, and `PatchRequest` | Bounded protocol inputs and validated outputs | [Resources](resources.md) and [PATCH](patch.md) |
| `SchemaRegistry`, `ResourceType`, validation, policy, and limit entry points | Registry, resource-type, policy, and validation context supplied by the adapter | [Schema validation and extensions](schema-validation-and-extensions.md) |
| Request-target, media-type, response, and `ETag` helpers | Framework-neutral HTTP and version metadata | [HTTP and ETag](http-and-etag.md) |
| Security-event claim, event, capability, and async metadata DTOs | Decoded RFC 9967 protocol data only | [Security events](security-events.md) |

## Workflow

### Request preconditions

Before a SCIM protocol operation reaches a crate transformation or backend
side effect, the adapter establishes all applicable preconditions:

- The deployment has established protected transport and peer/proxy trust, and
  the request is within operational quotas.
- The framework request target, headers, query, and bounded body have been
  decoded exactly once into the expected protocol inputs.
- Credentials and raw tokens stay outside SCIM resource values and diagnostic
  context. The adapter authenticates supplied credentials when authentication
  is required, or establishes an explicit, bounded anonymous caller context
  when policy permits anonymous access.
- The adapter has resolved the tenant and authorized the resulting caller
  context for the operation, target resource, requested attributes, and
  query/filter.
- Applicable consent and privacy/minimization policy has been resolved.
- The adapter has selected the intended schema registry and resource type,
  supplied explicit policies and protocol limits, and loaded any required
  current resource, related state, and version.
- Untrusted input will use the validating or strict domain path. A tolerant,
  raw, schema-free, or unchecked path is used only when the adapter supplies
  equivalent controls and documents that boundary.

When authentication is required, authentication failure is a terminal
precondition failure. Authorization failure is always terminal: the adapter
must not execute the requested SCIM operation or disclose whether an
unauthorized cross-tenant target exists.

### Operation workflow

1. Parse and validate the bounded protocol input with the selected registry,
   resource type, policies, and limits.
2. Derive or apply protocol intent against the authorized current state.
3. Validate the complete output for the operation before persistence or
   disclosure.
4. Perform application-level uniqueness, referential, version, and policy
   checks, then persist the state change and version atomically.
5. Safely emit or durably schedule the minimized audit event for the attempt
   and outcome; its recorded outcome must match the actual commit state.
6. Construct status, headers, and body from the validated committed outcome;
   the deployment then transports it over its protected boundary.

For RFC 9967, decoding an event payload is not a successful trust decision.
The adapter must establish JWT/JWS validity and application trust before using
claims, and it must not report delivery merely because an event DTO was
constructed. Reliable transport, retry, observation, and recovery require
deployment evidence.

### Success postconditions

A successful adapter outcome means all of the following are true:

- The caller context—authenticated or explicitly bounded anonymous—and the
  tenant, consent, and authorization decisions applied to the exact operation
  and response.
- The response resource or message passed the operation's output validation.
- Every state change, uniqueness decision, and version check committed
  atomically, and response metadata describes that committed state.
- A policy-compliant, minimized audit event was emitted without secret or
  sensitive diagnostic material.
- The response contains only authorized protocol data and safe errors or
  metadata, and the deployment has a protected path for returning it.
- If an RFC 9967 event is produced, its relationship to a committed outcome,
  trust decision, persistence state, and delivery state is explicit rather
  than inferred from decoded DTO construction.

### Failure postconditions

On any authentication, authorization, parse, validation, conflict, storage,
audit, or transport-preparation failure:

- No unauthorized operation or cross-tenant disclosure has occurred.
- State is either fully committed with its new version or not committed at all.
  A post-commit audit or response-delivery failure records the committed
  outcome and is not represented as an operation rollback.
- The adapter returns an appropriate bounded protocol/transport error without
  exposing storage internals or unsafe diagnostics.
- The attempt and failure outcome are audited when policy requires it, using
  minimized and protected fields.
- Retry, queue, or recovery state records the actual outcome; failure is never
  reclassified as success merely because work was accepted asynchronously.
- Unverified JWT/JWS input and undecided-trust RFC 9967 claims remain untrusted
  and cannot trigger delivery, recovery, or SCIM state changes.

At every stage, the adapter and deployment must never log or return
credentials, passwords, raw bearer or SET tokens, signing keys, private key
material, or unsafe internal diagnostics.

## Validation, limits, and errors

| Condition | Crate behavior | Adapter or deployment contract |
|---|---|---|
| Malformed, invalid, or over-limit protocol input | Return the domain's structured parse or validation error where supported | Bound work before parsing and translate failures without exposing unsafe diagnostics |
| Missing or invalid credentials when authentication is required | No caller-authentication decision | Fail before the operation; do not fall through to anonymous access |
| Explicitly permitted anonymous request | No anonymous-policy decision | Establish a bounded anonymous caller context and still authorize the operation, target, attributes, and query |
| Unauthorized or cross-tenant request | Protocol validation is not authorization | Fail closed before stateful work and avoid existence or tenant-boundary disclosure |
| Invalid output, uniqueness conflict, or stale version | Return validation or conditional metadata where the selected API supports it | Do not partially commit; map the actual conflict without leaking backend details |
| Runtime quota, queue, audit, or transport failure | No operational availability guarantee | Preserve the actual commit/delivery state, apply backpressure, and return only a safe bounded result |

## Ownership boundary

| Concern | Crate (`scimera`) | Adapter / application | Deployment / operator |
|---|---|---|---|
| Authentication | No caller-authentication API or trust decision | Establish caller context before an operation: authenticate when required or apply an explicit, bounded anonymous-request policy; never treat anonymous context as an authorization bypass | Operate identity-provider trust, credential-verification infrastructure, and secret material |
| Authorization | Validation, projection, and filtering are protocol mechanics, not access decisions | Authorize the operation, resource, attributes, filter/query, and response for the established caller context | Operate policy distribution and protect policy-administration access |
| Tenancy | No tenant model or isolation guarantee | Resolve the tenant before lookup; scope identifiers, uniqueness, authorization, storage, and response data to it | Isolate tenant configuration, data infrastructure, secrets, and operational access as required |
| HTTP and transport | Optional HTTP-neutral media type, status, header, request-target, ETag, and async metadata helpers | Bound and decode framework HTTP into the crate contract; construct the framework response from a validated outcome | Provide TLS and peer trust, trusted proxy configuration, certificate lifecycle, and reliable network transport |
| Storage and atomicity | Storage-agnostic transformations; in-memory PATCH rollback is not a storage transaction | Load current state, enforce uniqueness and referential rules, version-check, and persist the complete operation atomically | Operate durable storage, backup, recovery, replication, and failure monitoring |
| Limits, quotas, and backpressure | Enforce protocol limits only where the selected API accepts or defines them, such as Bulk planning limits | Bound request/body/query work before parsing; supply protocol policy and prevent unbounded backend execution | Enforce runtime rate limits, quotas, concurrency controls, backpressure, and capacity protection |
| Audit | Protocol outcomes can inform an audit record, but the crate cannot observe all application actions or prove event completeness | Emit a safely minimized event for every policy-relevant attempt and outcome, with established actor/caller context, tenant, target, and correlation context | Protect log confidentiality and integrity; define retention, access, export, monitoring, and disposal |
| Consent and privacy | Projection and returned/writeOnly behavior can shape data but do not establish consent or compliance | Resolve, enforce, and revoke applicable consent; minimize data before storage, logging, or disclosure | Select jurisdictional and regulatory policy and operate the required privacy controls |
| Cache awareness and lifetime | ETag and conditional-request helpers represent protocol validators; they do not operate a cache | Detect or receive change awareness, authorize invalidation or refresh, and keep cached state consistent | Choose and enforce cache lifetime/maximum-period policy and monitor cache operations |
| Identity-data migration | Resource models and transformations represent identity data; they do not orchestrate migration | Coordinate source/target connectors, mapping, sequencing, authorization, reconciliation, and rollback | Approve regional movement and operate protected bulk transfer, continuity, and recovery controls |
| RFC 9967 outcomes, trust, delivery, and recovery | Decoded claim/event DTOs, capability metadata, and optional async HTTP metadata only; these are not JWT/JWS validation, trusted SETs, or delivery | Bind committed SCIM outcomes to events, establish token validity before trusting decoded claims, authorize event actors/audiences, and manage event state and recovery workflows | Protect signing/verification keys and trust anchors; operate reliable SET transport, queues, retry/backpressure, monitoring, and disaster recovery |

The columns describe a boundary, not a mandated product topology. An
application may delegate work to libraries or services, but it remains
responsible for proving that the complete adapter and deployment contract is
met.

## Related reference

- [Support matrix](../support-matrix.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Security policy](../../SECURITY.md)
- [RFC 7642 traceability](../rfcs/rfc7642.md)
- [HTTP and ETag](http-and-etag.md)
- [Security events](security-events.md)
- [Generated public API reference](../reference/public-api/README.md)
