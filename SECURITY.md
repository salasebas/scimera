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
opt-in vendor compatibility normalization.

Adapters remain responsible for authentication, bearer-token handling, tenant
isolation, route authorization, request body extraction, storage uniqueness,
rate limits, and any authorization decision involving caller identity or
directory state. `scim-rs` is a protocol engine, not a server boundary.
