# RFC 9944 authentication, secrets, and trust

## Status

Proposed

## Context

EndpointApp authentication, certificate trust, FDO vouchers, and client tokens
cross crate, adapter, and deployment boundaries. The RFC leaves some state and
trust choices implicit. A permissive representation could allow an EndpointApp
with no authentication mechanism or expose secret material.

This record covers A-05, A-17, A-27, A-28, A-29, and A-34.

## Options

1. Store raw optional certificate/token fields and let adapters interpret every
   combination.
2. Use typed authentication outcomes and secret wrappers, with adapter
   contracts for trust, authorization, persistence, and downstream validation.
3. Require one fixed authentication method.

## Decision

Use option 2, subject to human Gate A approval.

- A-05: RFC 4648 determines standard base64 alphabet, padding, and
  non-alphabet rejection for `rootCA`. Certificate container/chain form and
  whether missing-root trust-anchor requirements apply literally to every auth
  mode remain unresolved and must not be implemented before Gate A.
- A-17: require an adapter choice between Direct and Forward FDO handling and
  fail closed without a handler. `returned=never` prohibits response exposure,
  not storage; any persistence needs explicit minimization, encryption,
  retention, and deletion policy.
- A-27: return `clientToken` according to `returned=default` only through an
  authorized response pipeline. Never include it in `Debug`, logs, telemetry,
  or public error detail.
- A-28: propose rejecting empty `certificateInfo` and requiring sufficient
  material for the selected auth mode. This is a local authentication policy,
  not an RFC 9944 obligation or schema-card constraint. The exact sufficiency
  rule is coupled to unresolved A-05 and the source-hierarchy ADR's requiredness
  decision and remains gated.
- A-29: propose a typed multiple-dNSName policy with fail-closed
  `RejectAmbiguous` as default. IDNA, DNS normalization, and authorization are
  adapter responsibilities and require security review.
- A-34: propose a typed outcome with `Certificate`, `Token`, `Both`, and
  `ExternalPrearranged`; an unauthenticated `None` state is invalid.

## Consequences

Future public APIs must make unauthenticated states unrepresentable and redact
secrets. No certificate container, trust scope, persistence policy, or external
authentication mechanism is selected in Phase 0.
