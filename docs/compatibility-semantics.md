# Compatibility Semantics

Compatibility normalization is explicit. Strict RFC parsing and validation do
not silently rewrite provider payloads.

`normalize_resource_for_profile` and `ScimConfig::normalize_resource` currently
support these real-world normalizations:

- Non-strict profiles convert known multi-valued attributes set to `null` into
  empty arrays. This covers payloads such as JumpCloud PUT bodies with
  `emails: null`.
- `CompatibilityProfile::MicrosoftEntra` also coerces string primary flags
  `"true"`/`"false"` into booleans for multi-valued attributes. This covers
  Entra-shaped payloads with fields such as `roles[].primary: "True"`.
- Strict RFC mode is intentionally a no-op. Non-Entra custom profiles do not
  coerce string primary flags.

The normalizer does not mount routes, execute storage operations, or authenticate
requests. Adapters choose when to apply it before deserializing or validating a
resource.

Vendor compatibility fixtures copied from `scim_v2` are stored under
`fixtures/vendors/` with attribution in `THIRD_PARTY_NOTICES.md`.
