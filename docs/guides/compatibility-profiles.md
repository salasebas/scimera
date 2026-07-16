# Compatibility Profiles and JSON Boundaries

> **Purpose and ownership:** the crate provides opt-in, evidence-backed normalization at named tolerant boundaries; adapters choose whether a provider profile is appropriate.

## Scope

Compatibility normalization is opt-in through `ScimConfig` and
`CompatibilityProfile`. JSON helpers are explicit message and resource
boundaries. This keeps provider shaping separate from strict SCIM validation.
Exact symbols are documented in rustdoc on
[docs.rs](https://docs.rs/scim-rs).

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

## Profile matrix

| Profile | Current behavior | Evidence boundary |
|---|---|---|
| `StrictRfc` | No normalization; non-RFC payloads remain rejected. | RFC behavior and strict tests |
| `MicrosoftEntra` | Converts known null multi-valued attributes to empty arrays and string `primary` values such as `"True"` or `"false"` to booleans; legacy and SCIM-job PATCH replace shapes have fixture coverage. | Public Entra documentation and synthetic fixtures |
| `Okta` | No-op normalizer; RFC-shaped User, Group, and group-member PATCH fixtures are exercised. | Public Okta documentation and synthetic fixtures |
| `OneLogin` | No-op normalizer; custom-field User and group-membership fixtures are exercised. | Public OneLogin documentation and synthetic fixtures |
| `GoogleWorkspace` | Documented no-op; no source-backed payload deviation is encoded. | No provider quirk currently evidenced |
| `Custom(name)` | Converts known null multi-valued attributes to empty arrays. | Copied JumpCloud-shaped fixture corpus |

Only `MicrosoftEntra` and `Custom(_)` currently coerce payloads. Provider
evidence must be public and license-compatible or a sanitized, approved capture,
and a new opt-in behavior requires a negative leakage test for strict and
unaffected profiles. The [vendor fixture policy](../../fixtures/vendors/README.md)
defines intake, attribution, and publication requirements.

Fixtures are evidence for specific normalization and serde boundaries, not
provider certification, marketplace approval, live tenant interoperability, or
complete provider conformance. Adapters still own routes, authentication,
authorization, persistence, and provisioning flows.

## Related docs

- [001 Naming, conventions, and facade](../contributing/public-api-design.md)
- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [005 Filter](filters.md)

## Runnable quickstart

The strict validation baseline is compiled in [`examples/validate_user.rs`](../../examples/validate_user.rs):

```bash
cargo run --example validate_user
```

Apply a named compatibility profile only before that strict boundary when
audited provider evidence requires normalization.

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `CompatibilityProfile` | Named provider behavior | explicit enum variant |
| `ScimConfig` | Opt-in engine/profile configuration | constructor/builder |
| `normalize_resource_for_profile` | Evidence-backed JSON normalization | function call |
| Strict message/resource types | Validation after normalization | `from_json_*`, registry validation |

## Workflow

1. Identify a provider profile from audited, sanitized evidence.
2. Parse raw JSON without conflating serde with validation.
3. Apply only the named normalization rules.
4. Re-enter the normal strict parser/registry validation path.
5. Keep provider transport, certification, and deployment policy in the adapter.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| No selected profile | Strict core behavior remains unchanged |
| Profile-specific documented deviation | Narrow normalization, then strict validation |
| Unknown schema/path or unsafe malformed input | Still fails closed |
| Provider certification claim | Never inferred from fixture compatibility |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Named profiles and narrow normalization | Selecting/enabling a profile per integration |
| Strict validation after normalization | Provider transport quirks and deployment policy |
| Sanitized fixture evidence requirements | Certification, contracts, credentials, and live testing |

## Related reference

- [Compatibility API](../reference/public-api/compat.md)
- [Vendor fixtures](../../fixtures/vendors/README.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
