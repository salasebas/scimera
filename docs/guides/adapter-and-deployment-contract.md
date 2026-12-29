# Adapter and deployment contract

> **Purpose and ownership:** `scimera` owns framework-neutral SCIM protocol
> types and transformations; adapters own application decisions and execution,
> while deployments own operational trust, protection, and reliability.

`scimera` is a protocol engine, not a request handler or security boundary.
This guide defines the contract an integration must finish without prescribing
a web framework, authentication scheme, storage system, consent model, cache
duration, retention period, or jurisdictional policy.

## Quickstart

Run the existing examples that exercise the two crate-owned slices used by
this contract:

```bash
cargo run --example http_helpers --all-features
cargo run --example validate_user
```

[`examples/http_helpers.rs`](../../examples/http_helpers.rs) demonstrates
HTTP-neutral request, response, ETag, and asynchronous metadata helpers.
[`examples/validate_user.rs`](../../examples/validate_user.rs) demonstrates
strict resource validation. These examples do not mount routes, authenticate
or authorize callers, isolate tenants, persist state, emit audit records,
deliver SETs, or prove any other complete adapter or deployment guarantee.

Before exposing a SCIM operation, use this integration checklist:

1. Bound and decode the framework request into the crate's protocol contract.
2. Establish caller context by authenticating credentials when required or
   applying an explicit, bounded anonymous-request policy; resolve the tenant
   and authorize the operation, resource, attributes, and query before any
   stateful work.
3. Resolve applicable consent and privacy policy.
4. Supply the intended schema registry, resource type, policies, limits,
   current state, and version to a validating or strict crate entry point.
5. Validate the intended state, then atomically persist each executed
   state-changing operation, its version, and a minimized durable audit/outbox
   intent (or provide an equivalent recoverable guarantee).
6. Materialize committed identifiers, metadata, version, location, ETag, and
   the authorized/minimized response; validate that exact final
   message-and-header set before serialization.
7. Record and recover audit and response-delivery state without misreporting
   whether the mutation committed.
8. Operate the integration behind protected transport, managed secrets,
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
  decoded exactly once into the expected protocol inputs. Split the raw query
  into pairs before decoding, so an encoded `&` stays inside its value.
- A GET filter that carries sensitive data is refused. Read
  `Query::filter`, return 403 with `ScimType::Sensitive`, and accept the
  same search through POST ([RFC 7644 §7.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2)).
- Caller authentication credentials and transport tokens stay outside SCIM
  resource values and diagnostic context. This does not prohibit authorized
  standard writeOnly SCIM input such as `User.password` on create, replace, or
  PATCH: the adapter may accept that sensitive input but must never log, echo,
  serialize into a response, or otherwise disclose it. The adapter
  authenticates supplied caller credentials when authentication is required,
  or establishes an explicit, bounded anonymous caller context when policy
  permits anonymous access.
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
3. Validate the complete intended resource or message before persistence.
4. Perform application-level uniqueness, referential, version, and policy
   checks, then commit the state change, version, and a minimized durable
   audit/outbox intent in one framework-neutral durable boundary. An
   alternative is acceptable only when it provides an equivalent recoverable
   guarantee that no committed mutation can be lost from the audit trail.
   For a non-mutating operation, durably record or schedule the
   policy-required audit outcome before successful adapter completion.
   External audit-sink delivery may happen later.
5. Materialize the committed identifier, `meta`, version, location, and ETag,
   then apply response authorization, projection, returned/writeOnly rules,
   and privacy minimization.
6. Validate the exact final response resource or message and its headers before
   serialization or transport. If this final validation fails, do not pretend
   that committed state rolled back: return only a safe bounded failure and
   durably record the actual mutation, audit, response-construction, and
   delivery states for recovery.
7. Serialize and transport only the validated final response.

Atomicity is scoped to each executed state-changing SCIM operation, not
automatically to an entire request or Bulk batch. A request-wide failure found
before execution changes no state. In Bulk, an adapter may retain earlier
successful operations when a later operation fails or `failOnErrors` stops
execution; it must report the actual per-operation outcomes described in the
[Bulk guide](bulk.md).

For RFC 9967, constructing or decoding an event payload is not a successful
trust or delivery decision. Publishers and receivers follow the separate
adapter/deployment workflows in the [security-event guide](security-events.md).
The adapter owns SET generation and the signing, encryption, verification, and
decryption application workflow: it constructs the claims, invokes or
orchestrates those protected cryptographic operations, makes the resulting
trust and authorization decisions, and manages persistence, recovery, and
privacy. The deployment keeps signing keys and trust anchors in protected
cryptographic facilities and operates reliable transport.

Every asynchronous completion or result-retrieval request independently
establishes caller context, tenant, and authorization before lookup or
disclosure. A `Location`, transaction ID, or job ID is correlation data, not a
bearer credential, and an unauthorized caller must not learn whether a
cross-tenant result exists.

### Prepare names and passwords

RFC 7644 §§5 and 7.8 require the same preparation in every comparison. Scimera
prepares what it compares. The adapter prepares what it stores or compares
itself:

- **Unique `userName`:** put a unique constraint on `PreparedUserName`, scoped to
  the tenant, and keep the submitted name in its own column. Check and write in
  one transaction, and return 409 `uniqueness` on a conflict. `PreparedUserName::new`
  returns 400 `invalidValue` for a name that the profile rejects. `Scim::create`
  does not make this check.
- **Password storage:** hash `PreparedPassword`, never the raw text, and reject
  the write when it returns an error.
- **Password check:** prepare the candidate, then verify it against the hash. A
  candidate that cannot be prepared does not match. Return the same failure as for
  a wrong password.
- **Hashes made from raw text:** a prepared candidate can fail against them when
  the password has control characters or characters outside ASCII. Some emoji
  cannot be prepared at all. Make those users reset the password. Do not fall back
  to the raw text, because RFC 7644 §5 requires preparation before the comparison.
- **Filters in the store:** compare `Scim::comparison_key` values, as
  [Filters](filters.md#filters-in-your-own-store) shows.
- **Upgrades:** recompute stored names and keys when the `icu_*` crates in your
  lockfile move to a new Unicode version. A `cargo update` can do that without a
  new Scimera release. Two stored names can then collide, so check before you add
  the constraint again.

### Success postconditions

A successful adapter outcome means all of the following are true:

- The caller context—authenticated or explicitly bounded anonymous—and the
  tenant, consent, and authorization decisions applied to the exact operation
  and response.
- The response resource or message passed the operation's output validation.
- Each executed state change, uniqueness decision, and version check committed
  atomically for that operation, and response metadata describes that
  committed state.
- A policy-compliant, minimized audit record or delivery intent exists durably
  without secret or sensitive diagnostic material. For a mutation it committed
  with the state change (or through an equivalent recoverable guarantee);
  successful adapter completion does not require that an external audit sink
  has already received it.
- The response contains only authorized protocol data and safe errors or
  metadata, and the deployment has a protected path for returning it.
- If an RFC 9967 event is produced, its relationship to a committed outcome,
  trust decision, persistence state, and delivery state is explicit rather
  than inferred from decoded DTO construction.

### Failure postconditions

On any authentication, authorization, parse, validation, conflict, storage,
audit, or transport-preparation failure:

- No unauthorized operation or cross-tenant disclosure has occurred.
- For each executed state-changing operation, state is either fully committed
  with its new version or not committed at all. Bulk can retain and report
  prior successful operations. A post-commit final-validation, external
  audit-delivery, or response-delivery failure records the committed outcome
  and is not represented as an operation rollback.
- The adapter returns an appropriate bounded protocol/transport error without
  exposing storage internals or unsafe diagnostics.
- The attempt and failure outcome are audited when policy requires it, using
  minimized and protected fields.
- Retry, queue, or recovery state records the actual outcome; failure is never
  reclassified as success merely because work was accepted asynchronously.
- Unverified JWT/JWS input and undecided-trust RFC 9967 claims remain untrusted
  and cannot trigger delivery, recovery, or SCIM state changes.

At every stage, logs, diagnostics, errors, unauthorized or non-SET responses,
and ordinary SCIM resource responses must never expose caller credentials,
passwords, raw bearer or SET tokens, signing keys, private key material, or
unsafe internal diagnostics. A separately authenticated and authorized,
protected RFC 9967 delivery endpoint may return the intended signed or
encrypted SET to its authorized recipient; that narrow delivery is not
permission to log, echo in errors, or disclose the token elsewhere.

## Validation, limits, and errors

| Condition | Crate behavior | Adapter or deployment contract |
|---|---|---|
| Malformed, invalid, or over-limit protocol input | Return the domain's structured parse or validation error where supported | Bound work before parsing and translate failures without exposing unsafe diagnostics |
| Missing or invalid credentials when authentication is required | No caller-authentication decision | Fail before the operation; do not fall through to anonymous access |
| Explicitly permitted anonymous request | No anonymous-policy decision | Establish a bounded anonymous caller context and still authorize the operation, target, attributes, and query |
| Unauthorized or cross-tenant request | Protocol validation is not authorization | Fail closed before stateful work and avoid existence or tenant-boundary disclosure |
| Invalid intended output, uniqueness conflict, or stale version | Return validation or conditional metadata where the selected API supports it | Before commit, make no state change; after commit, a final-response validation failure must safely report and audit the true committed state rather than claim rollback |
| Runtime quota, queue, audit, or transport failure | No operational availability guarantee | Preserve the actual commit/delivery state, apply backpressure, and return only a safe bounded result |

## Ownership boundary

| Concern | Crate (`scimera`) | Adapter / application | Deployment / operator |
|---|---|---|---|
| Authentication | No caller-authentication API or trust decision | Establish caller context before an operation: authenticate when required or apply an explicit, bounded anonymous-request policy; never treat anonymous context as an authorization bypass | Operate identity-provider trust, credential-verification infrastructure, and secret material |
| Authorization | Validation, projection, and filtering are protocol mechanics, not access decisions | Authorize the operation, resource, attributes, filter/query, and response for the established caller context | Operate policy distribution and protect policy-administration access |
| Tenancy | No tenant model or isolation guarantee | Resolve the tenant before lookup; scope identifiers, uniqueness, authorization, storage, and response data to it | Isolate tenant configuration, data infrastructure, secrets, and operational access as required |
| HTTP and transport | Optional HTTP-neutral media type, status, header, request-target, ETag, and async metadata helpers | Bound and decode framework HTTP into the crate contract; construct the framework response from a validated outcome | Provide TLS and peer trust, trusted proxy configuration, certificate lifecycle, and reliable network transport |
| Storage and atomicity | Storage-agnostic transformations; in-memory PATCH rollback is not a storage transaction | Load current state, enforce uniqueness and referential rules, version-check, and persist each executed state-changing operation atomically; Bulk may retain prior successes and must report actual per-operation outcomes | Operate durable storage, backup, recovery, replication, and failure monitoring |
| Limits, quotas, and backpressure | Enforce protocol limits only where the selected API accepts or defines them, such as Bulk planning limits | Bound request/body/query work before parsing; supply protocol policy and prevent unbounded backend execution | Enforce runtime rate limits, quotas, concurrency controls, backpressure, and capacity protection |
| Audit | Protocol outcomes can inform an audit record, but the crate cannot observe all application actions or prove event completeness | Commit a mutation/version and its minimized audit/outbox intent in one durable boundary, or provide an equivalent recoverable guarantee; durably record non-mutating outcomes before successful completion; track mutation, external audit delivery, response construction, and response delivery truthfully | Protect log confidentiality and integrity; operate external sink delivery and define retention, access, export, monitoring, recovery, and disposal |
| Consent and privacy | Projection and returned/writeOnly behavior can shape data but do not establish consent or compliance | Resolve, enforce, and revoke applicable consent; minimize data before storage, logging, or disclosure | Select jurisdictional and regulatory policy and operate the required privacy controls |
| Cache awareness and lifetime | ETag and conditional-request helpers represent protocol validators; they do not operate a cache | Detect or receive change awareness, authorize invalidation or refresh, and keep cached state consistent | Choose and enforce cache lifetime/maximum-period policy and monitor cache operations |
| Identity-data migration | Resource models and transformations represent identity data; they do not orchestrate migration | Coordinate source/target connectors, mapping, sequencing, authorization, reconciliation, and rollback | Approve regional movement and operate protected bulk transfer, continuity, and recovery controls |
| SSO and identity federation | SCIM resource and operation types do not orchestrate federation | Select and operate the federation flow, identity mapping, authentication-result handling, and authorization; authorize and minimize any SCIM identity data exchanged by that flow | Protect federation trust/configuration and authentication-result transport |
| RFC 9967 token and application workflow | Decoded claim/event DTOs, capability metadata, and optional async HTTP metadata only; these are not JWT/JWS validation, trusted SETs, or delivery | Own publisher SET generation and the signing/encryption workflow by invoking or orchestrating protected operations; authorize recipients; invoke protected verification/decryption and decide receiver trust; own event persistence, acknowledgement eligibility, recovery, and privacy | Keep signing/verification keys and trust anchors in protected cryptographic facilities without exposing key material |
| RFC 9967 transport and operations | No push/poll transport, queue, stream, retry, or delivery implementation | Provide explicit durable-persistence confirmation before a received SET may be acknowledged; independently authenticate and authorize async result retrieval | Operate reliable push/poll transport, queues, retry/backpressure, TLS, monitoring, and disaster recovery; wait for adapter persistence confirmation before acknowledging receipt |

The columns describe a boundary, not a mandated product topology. An
application may delegate work to libraries or services, but it remains
responsible for proving that the complete adapter and deployment contract is
met.

## Related reference

- [Support matrix](../support-matrix.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Security policy](../../SECURITY.md)
- [HTTP and ETag](http-and-etag.md)
- [Security events](security-events.md)
- [Generated public API reference](../reference/public-api/README.md)
