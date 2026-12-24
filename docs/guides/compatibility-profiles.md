# Compatibility Profiles and JSON Boundaries

> **Purpose and ownership:** the crate provides opt-in, evidence-backed normalization at named tolerant boundaries; adapters choose whether a provider profile is appropriate.

## Scope

Compatibility normalization is opt-in through `CompatibilityProfile`. It stays
separate from SCIM validation. Exact symbols are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{CompatibilityProfile, Scim, User};

let mut body: serde_json::Value = serde_json::from_slice(raw_body)?;
CompatibilityProfile::MicrosoftEntra.normalize(&mut body);
let user: User = Scim::default().create(body.to_string())?;
```

## Semantics and limits

Profiles normalize known compatibility shapes. They do not make a provider
request trusted, authorize it, or change the schema registry's rules. The
tolerant methods are separate from profiles: `bulk_tolerant`, `query_tolerant`,
`search_tolerant`, and `validate_tolerant` each accept one named set of
deviations.

Preserve raw input only where an adapter needs it for a clear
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
| `CompatibilityProfile` | Named provider behavior | enum variant, `CompatibilityProfile::normalize` |
| `Scim` | Validation after normalization | `Scim::create`, `replace`, `patch` |

## Workflow

1. Identify a provider profile from audited, sanitized evidence.
2. Parse raw JSON without conflating serde with validation.
3. Apply only the named normalization rules.
4. Read the result with the normal `Scim` methods.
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
