# Security Policy

This project is experimental. SCIM implementations often sit on sensitive user
provisioning paths, so do not use this crate as a production authorization or
identity boundary until the relevant APIs are explicitly documented as stable.

## Reporting a Vulnerability

Please report suspected vulnerabilities privately through GitHub Security
Advisories when available. If a private channel is not available, open a
minimal public issue that does not include exploit details and ask for a private
disclosure channel.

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
and atomicity, protocol policy and limits, async job semantics, outcome-to-event
mapping, SET generation/signing/verification, event authorization and recovery,
and any decision involving caller identity or directory state.

Deployments remain responsible for TLS and peer trust, secrets and signing-key
protection, runtime quotas, rate limiting and backpressure, reliable queues and
transport, log protection/retention/access, and jurisdictional or regulatory
policy. Decoded RFC 9967 DTOs do not establish JWT validity, SET trust, or
delivery. `scimera` is a protocol engine, not a server or operational trust
boundary.

For the public support boundary and standards evidence, see
[`docs/support-matrix.md`](docs/support-matrix.md) and
[`docs/rfcs/README.md`](docs/rfcs/README.md). The
[adapter and deployment contract](docs/guides/adapter-and-deployment-contract.md)
defines the framework-neutral request and operational boundary. Security
requirements and adapter/deployment ownership must be recorded in the matching
per-RFC file.
