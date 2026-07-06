# Compatibility Semantics

Compatibility hooks are explicit. Strict RFC parsing and validation do not
silently rewrite provider payloads, and fixture-backed normalization is not
provider-approved interoperability.

See [Vendor Flow Validation](vendor-flow-validation.md) for real-flow validation
status, fixture intake rules, and provider approval boundaries. See
[Support Matrix](support-matrix.md) for the public support summary.

`normalize_resource_for_profile` and `ScimConfig::normalize_resource` use the
selected profile only. Behavior is intentionally small and fixture-backed:

| Profile | Current intended behavior | Evidence | Strict-mode behavior |
|---|---|---|---|
| `StrictRfc` | no normalization | RFC7643/RFC7644 | reject non-RFC payloads |
| `MicrosoftEntra` | null multi-valued arrays plus string `primary` coercion; PATCH legacy/new replace fixture coverage | Microsoft Entra SCIM provisioning and compatibility docs: <https://learn.microsoft.com/en-us/entra/identity/app-provisioning/use-scim-to-provision-users-and-groups>, <https://learn.microsoft.com/en-us/entra/identity/app-provisioning/application-provisioning-config-problem-scim-compatibility> | no implicit unless profile selected |
| `Okta` | RFC-shaped User/Group lifecycle and group member PATCH fixtures; no confirmed lossy normalization | Okta SCIM 2.0 integration docs: <https://developer.okta.com/docs/guides/scim-provisioning-integration-prepare/main/> | no implicit |
| `OneLogin` | RFC-shaped user custom-field and group-membership fixtures; no confirmed lossy normalization | OneLogin SCIM schema/test-app docs: <https://developers.onelogin.com/scim/define-user-schema>, <https://developers.onelogin.com/scim/create-app> | no implicit |
| `GoogleWorkspace` | documented no-op; no official custom SCIM payload quirk is encoded in this crate | no source-backed deviation identified | no implicit |
| `Custom(name)` | null multi-valued array compatibility only | existing JumpCloud fixture corpus | no implicit |

Confirmed normalizations:

- `CompatibilityProfile::Custom(_)` and `CompatibilityProfile::MicrosoftEntra`
  convert known multi-valued attributes set to `null` into empty arrays. This
  covers payloads such as JumpCloud PUT bodies with `emails: null`.
- `CompatibilityProfile::MicrosoftEntra` also coerces string primary flags
  `"true"`/`"false"` into booleans for multi-valued attributes. This covers
  Entra-shaped payloads with fields such as `roles[].primary: "True"`.
- `StrictRfc`, `Okta`, `OneLogin`, and `GoogleWorkspace` are no-op
  normalizers until a fixture-backed provider deviation is added.

The normalizer does not mount routes, execute storage operations, or authenticate
requests. Adapters choose when to apply it before deserializing or validating a
resource.

Vendor compatibility fixtures are stored under `fixtures/vendors/`. Copied
fixtures are attributed in `THIRD_PARTY_NOTICES.md`; synthetic fixtures are
minimal examples derived from public provider documentation and contain no
secrets.
