# Security Events

> **Purpose and ownership:** the crate models decoded RFC 9967 event claims and
> payloads; adapters own token generation, the signing/encryption/verification
> application workflow, trust, persistence, recovery, and privacy, while
> deployments own key/trust-material custody, protected cryptographic
> facilities, and reliable transport.

## Scope

The security-event domain models decoded RFC 9967 SCIM Security Event Token
claims and payloads. It does not sign, verify, encrypt, deliver, store, or
authorize tokens. Exact types are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::security_event::SecurityEventClaims;

let claims = SecurityEventClaims::from_json_value(decoded_claims)?;
```

## Primary entry points

- `SecurityEventClaims::from_json_*` parses and validates decoded claim JSON.
  The explicitly named `from_json_*_unvalidated` helpers deserialize without that
  validation.
- `SecurityEventAudience`, `ScimSubjectId`, `SecurityEventMap`, and
  `SecurityEventPayload` model and validate the claims' nested values.
- `SecurityEventPayload::from_uri_value` validates payload selection against a
  SCIM event URI. Its `_unvalidated` counterpart is an explicit lower-level boundary.
- `ProvisioningEventPayload` and `EmptyEventPayload` represent supported
  payload forms. `SecurityEventsConfig` advertises accepted event capability
  metadata in Service Provider Configuration.

## Validation boundary

Validated claims require non-empty core claims, a SCIM `sub_id`, valid event
payloads, and transaction data where async responses require it. Decoding JSON
does not authenticate a SET. An adapter invokes or orchestrates protected
verification/decryption, establishes JWS/JWT integrity and issuer policy before
using decoded claims, then decides event authorization, replay, persistence,
recovery, and privacy policy. The deployment supplies the protected
cryptographic facility, but key and trust-anchor custody remains
deployment-owned.

Every asynchronous completion or result-retrieval request independently
establishes authentication or an explicitly permitted bounded caller context,
tenant, and authorization. A `Location`, transaction ID, or job ID is not a
bearer credential. Lookup and errors must not disclose whether an unauthorized
cross-tenant event or result exists.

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
| Event URI constants | Standard event identifiers | `SCIM_EVENT_URI_*` constants |
| Security-event capability DTOs | Discovery metadata | builders/constructors |

## Publisher workflow

1. The adapter binds an authorized, committed application outcome to an event
   and applies audience, privacy, minimization, and replay/transaction policy.
2. The adapter constructs and validates the claims and payload with crate
   helpers.
3. The adapter owns and completes the SET signing/encryption application
   workflow: it authorizes the recipient, generates the SET, and invokes or
   orchestrates protected signing and encryption through a
   deployment-operated cryptographic facility, without exposing key material
   to application data, logs, or responses.
4. The adapter durably records publisher event and recovery state before
   claiming application completion or delivery eligibility.
5. The deployment pushes or exposes the signed/encrypted SET through its
   reliable, protected transport and records retries, backpressure, and actual
   delivery state without treating token construction as delivery.

## Receiver workflow

1. The deployment receives the SET over a protected push or poll transport and
   hands it to the adapter without logging or exposing the raw token.
2. The adapter invokes or orchestrates protected verification/decryption and
   decides issuer/audience trust, replay, authorization, and privacy policy.
   The deployment-custodied trust material is used only inside the protected
   cryptographic facility.
3. The adapter parses and validates decoded claims and typed payloads with
   crate helpers, then applies authorized application behavior.
4. The adapter durably persists the event, application outcome, acknowledgement
   eligibility, and recovery state for direct delivery, or durably persists
   the indirect-delivery reference and recovery state before acknowledgement.
5. The deployment waits for explicit adapter confirmation of that durable
   persistence before acknowledging receipt. Persistence failure or missing
   confirmation must not be acknowledged as success; retry/recovery state must
   preserve the actual outcome.

Logs, diagnostics, errors, unauthorized/non-SET responses, and ordinary SCIM
resource responses never expose raw SETs. A separately authenticated and
authorized protected SET delivery endpoint may return its intended signed or
encrypted token to the authorized recipient.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed decoded claims or event payload | Structured security-event error |
| Unknown/custom event URI | Preserved as an unknown payload after structural validation |
| Invalid signature, issuer trust, replay, or encryption | Adapter-owned cryptographic-workflow and trust decision using a deployment-protected facility |
| Sensitive event disclosure | Adapter privacy/authorization policy |
| Receiver persistence failure | No acknowledgement; adapter recovery state and deployment retry preserve the actual outcome |

## Ownership boundary

| Crate-owned | Adapter-owned | Deployment-owned |
|---|---|---|
| Decoded claim and payload DTOs | Publisher SET generation, recipient authorization, and the signing/encryption application workflow, including invocation/orchestration of protected operations | Signing/verification key and trust-anchor custody and protected cryptographic facilities |
| Event URI constants and structural validation | Invocation/orchestration of protected verification/decryption; receiver trust and authorization decisions; durable direct/indirect persistence, acknowledgement eligibility, and recovery | Reliable push/poll transport, queues, retry/backpressure, TLS, and acknowledgement only after explicit persistence confirmation |
| Capability metadata shapes | Replay defense, event/application state, and privacy/minimization policy | Secret lifecycle, monitoring, and disaster recovery |

## Related reference

- [Security-event API](../reference/public-api/security-event.md)
- [Standards traceability](../standards-traceability.md)
- [Support matrix](../support-matrix.md)
