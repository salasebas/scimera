# Security Events

## Scope

The security-event domain models decoded RFC 9967 SCIM Security Event Token
claims and payloads. It does not sign, verify, encrypt, deliver, store, or
authorize tokens. The exact types are in
[public-api/security-event.md](public-api/security-event.md).

```rust
use scim_rs::v2::SecurityEventClaims;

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
issuer policy before handing decoded claims to this API, then decide delivery,
replay, persistence, recovery, and authorization policy itself.

## Related docs

- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [011 HTTP and ETag](011-http-and-etag.md)
- [Security-event support boundary](../support-matrix.md)
