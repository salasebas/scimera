# Security Events

> **Purpose and ownership:** the crate models decoded RFC 9967 event claims and
> payloads; adapters own token and event decisions, while deployments own key
> protection and reliable delivery.

## Scope

The security-event domain models decoded RFC 9967 SCIM Security Event Token
claims and payloads. It does not sign, verify, encrypt, deliver, store, or
authorize tokens. Exact types are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::SecurityEventClaims;

let claims = SecurityEventClaims::from_json_value(decoded_claims)?;
claims.validate()?;
```

## Primary entry points

- `SecurityEventClaims::from_json_*` parses and validates decoded claim JSON.
  The explicitly named `from_json_*_raw` helpers deserialize without that
  validation.
- `SecurityEventAudience`, `ScimSubjectId`, `SecurityEventMap`, and
  `SecurityEventPayload` model and validate the claims' nested values.
- `SecurityEventPayload::from_uri_value` validates payload selection against a
  SCIM event URI. Its `_raw` counterpart is an explicit lower-level boundary.
- `ProvisioningEventPayload` and `EmptyEventPayload` represent supported
  payload forms. `SecurityEventsConfig` advertises accepted event capability
  metadata in Service Provider Configuration.

## Validation boundary

Validated claims require non-empty core claims, a SCIM `sub_id`, valid event
payloads, and transaction data where async responses require it. Decoding JSON
does not authenticate a SET. An adapter must verify JWS/JWT integrity and
issuer policy before handing decoded claims to this API, then decide event
authorization, replay, persistence, and recovery policy. The deployment
protects trust material and operates reliable delivery.

## Related docs

- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [011 HTTP and ETag](http-and-etag.md)
- [Adapter and deployment contract](adapter-and-deployment-contract.md)
- [Security-event support boundary](../support-matrix.md)

## Runnable quickstart

See [`examples/security_event.rs`](../../examples/security_event.rs):

```bash
cargo run --example security_event
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `SecurityEventClaims` | Decoded SET claims | `from_json_*`, `validate` |
| `SecurityEventPayload` | Typed SCIM event payload | constructors/JSON helpers |
| Event URI constants | Standard event identifiers | `SCIM_*_EVENT_URI` constants |
| Security-event capability DTOs | Discovery metadata | builders/constructors |

## Workflow

1. Verify and decode JWT/JWS/JWE in the adapter.
2. Parse decoded claims with crate JSON helpers.
3. Validate required event structure and typed payloads.
4. Apply event authorization, privacy, and replay policy.
5. Persist event and recovery state in the adapter, then hand authorized events
   to deployment-owned reliable delivery.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed decoded claims or event payload | Structured security-event error |
| Unknown/custom event URI | Preserved as an unknown payload after structural validation |
| Invalid signature, issuer trust, replay, or encryption | Adapter-owned |
| Sensitive event disclosure | Adapter privacy/authorization policy |

## Ownership boundary

| Crate-owned | Adapter-owned | Deployment-owned |
|---|---|---|
| Decoded claim and payload DTOs | JWT/JWS validity and issuer/audience trust decisions, JWE policy | Signing/verification key and trust-anchor protection |
| Event URI constants and structural validation | Stream semantics, event persistence, recovery state | Reliable push/poll transport, queues, retry/backpressure, and monitoring |
| Capability metadata shapes | Replay defense, event authorization, privacy | Secret lifecycle and disaster recovery |

## Related reference

- [Security-event API](../reference/public-api/security-event.md)
- [Standards traceability](../standards-traceability.md)
- [Support matrix](../support-matrix.md)
