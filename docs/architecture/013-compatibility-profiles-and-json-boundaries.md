# Compatibility Profiles and JSON Boundaries

## Scope

Compatibility normalization is opt-in through `ScimConfig` and
`CompatibilityProfile`. JSON helpers are explicit message and resource
boundaries. This keeps provider shaping separate from strict SCIM validation.
The exact symbols are in [public-api/compat.md](public-api/compat.md) and the
resource and message references linked from the relevant domain documents.

```rust
use scim_rs::v2::{CompatibilityProfile, ScimConfig};

let config = ScimConfig::new()
    .profile(CompatibilityProfile::MicrosoftEntra);
let mut resource = provider_json;
config.normalize_resource(&mut resource);
```

## JSON workflow

1. Deserialize with a domain-specific `from_json_str`, `from_json_slice`, or
   `from_json_value` helper.
2. Apply a compatibility profile only when the integration intentionally
   selects one.
3. Use the domain's strict `validate`, `validate_with_limits`, or registry
   validation entry point.
4. Serialize with `to_json_string` or `to_json_value` at the adapter boundary.

`BulkRequest`, list/search types, and filter helpers distinguish strict and
explicitly tolerant parsing. A tolerant value does not silently become strict:
callers choose `into_strict` or the corresponding strict validation path.

## Semantics and limits

Profiles normalize known compatibility shapes; they do not make a provider
request trusted, authorize it, or change the schema registry's strict rules.
Use `ScimConfig::limits` to share caller-selected `ScimLimits` across bounded
input handling. Preserve raw input only where an adapter needs it for a clear
error response or audit record, and do not retain sensitive input unnecessarily.

## Related docs

- [001 Naming, conventions, and facade](001-naming-conventions-and-facade.md)
- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [005 Filter](005-filter.md)
- [Compatibility semantics](../compatibility-semantics.md)
