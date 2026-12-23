# Security Policy

This project is experimental. SCIM implementations often sit on sensitive user
provisioning paths, so do not use this crate as a production authorization or
identity boundary until the relevant APIs are explicitly documented as stable.

## Reporting a Vulnerability

Use [GitHub private reporting](https://github.com/salasebas/scimera/security/advisories/new)
when available. If the form is unavailable, open a public issue asking only
for a private contact. Keep the affected path, reproduction, and impact private
until the maintainer coordinates disclosure.

Include the package name, version or commit, feature flags, and a minimal
reproduction with synthetic identities. Remove tenant identifiers, credentials,
tokens, and production payloads. A report about `scim-rs` should also include
the resolved `scimera` version.

## Scope

Security-sensitive crate behavior includes schema URNs, extension handling,
required attribute validation, operation-aware validation, projection,
writeOnly/returned-never handling, filter parsing/evaluation, PATCH path
resolution and rollback, Bulk limits/failOnErrors handling, ETag helpers, and
opt-in vendor compatibility normalization. RFC 9967 Security Events support in
this crate is limited to discovery DTOs, schema metadata, and decoded claim and
event payload models, plus optional HTTP async metadata helpers; it is not a
Security Event Token server or JWT validation boundary.

ETag helpers validate HTTP entity-tag syntax before values can be represented as
`ETag`. HTTP adapters should emit ETags through the typed helpers, such as
`ETag::to_header_value` when the `http` feature is enabled, instead of writing
raw strings to response headers.

Adapters remain responsible for authentication, bearer-token handling, tenant
isolation, route authorization, bounded request extraction, storage uniqueness
and per-operation atomicity, durable audit/outbox intent, protocol policy and
limits, independently authorized async completion retrieval, outcome-to-event
mapping, SET generation, invocation or orchestration of protected
signing/encryption/verification operations, resulting trust and authorization
decisions, durable persistence before acknowledgement, recovery and privacy
decisions, and any decision involving caller identity or directory state.

Deployments remain responsible for TLS and peer trust, secrets and signing-key
and trust-anchor custody, protected cryptographic facilities, runtime quotas,
rate limiting and backpressure, reliable push/poll queues and transport,
acknowledgement only after explicit adapter persistence confirmation, log
protection/retention/access, and jurisdictional or regulatory policy. Decoded
RFC 9967 DTOs do not establish JWT validity, SET trust, persistence, or
delivery. `scimera` is a protocol engine, not a server or operational trust
boundary.

Logs, diagnostics, errors, unauthorized/non-SET responses, and ordinary SCIM
resource responses must not expose caller credentials, passwords, raw bearer
or SET tokens, signing keys, private key material, or unsafe internals. A
separately authenticated and authorized protected RFC 9967 delivery endpoint
may return its intended signed or encrypted SET to the authorized recipient.
Authorized `User.password` create, replace, or PATCH input remains valid
writeOnly SCIM input, but it must never be logged, echoed, or disclosed.

For the public support boundary and standards evidence, see
[`docs/support-matrix.md`](docs/support-matrix.md) and
[`docs/rfcs/README.md`](docs/rfcs/README.md). The
[adapter and deployment contract](docs/guides/adapter-and-deployment-contract.md)
defines the framework-neutral request and operational boundary. Security
requirements and adapter/deployment ownership must be recorded in the matching
per-RFC file.
