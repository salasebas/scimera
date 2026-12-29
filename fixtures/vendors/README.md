# Vendor Fixtures

These fixtures are kept as compatibility fixtures for `scimera`. They are
minimal and contain no bearer tokens, customer identifiers, or service-owned
secrets. They are evidence for specific normalization and serde boundaries,
not provider certification, marketplace/gallery approval, live tenant
interoperability, or complete provider conformance.

Copied fixtures from `scim_v2` test data:

- `jumpcloud_create_user.json`
- `jumpcloud_put_user_full.json`
- `jumpcloud_put_user_minimal.json`
- `entra_user_creation_test.json`

Original project: <https://github.com/ShiftControl-io/scim-v2-rust>
Original license: MIT
Original copyright: Copyright (c) [2024] [Shift Control Pte. Ltd.]

Synthetic fixtures derived from public provider documentation:

- `okta_user_create.json`
- `okta_group_create.json`
- `okta_group_patch_members.json`
- `okta_group_patch_rename.json`: `PATCH /Groups/{id}` that renames a group,
  from [Okta's SCIM 2.0 reference](https://developer.okta.com/docs/api/openapi/okta-scim/guides/scim-20/),
  section "Update a specific group name", read on 2026-12-28
- `entra_patch_legacy_replace.json`
- `entra_patch_scim_job_replace.json`
- `onelogin_user_custom_fields.json`
- `onelogin_group_membership.json`

`GoogleWorkspace` is covered by an explicit no-op profile test instead of a
fixture because no source-backed payload deviation is currently encoded.

Selected vendor fixtures are also referenced by the conformance corpus under
`fixtures/conformance/` to keep cross-feature protocol regressions in one
runner.

Future real-flow fixtures must be minimized to the smallest payload that proves
a provider quirk. Remove bearer tokens, API tokens, tenant identifiers, customer
identifiers, private URLs, email addresses tied to real people, trace IDs, and
service-owned secrets. Replace identifiers with stable synthetic examples.

When adding a fixture, record provider, flow, endpoint shape, source type, and
capture or source date in this file. Opt-in compatibility hooks also need a
negative leakage test proving strict RFC behavior or unaffected profiles do not
receive the normalization.

Before publication, confirm that a fixture comes from a public,
license-compatible source or that a captured payload has been sanitized and
explicitly approved for publication. Record its source and attribution here,
and add copied third-party material to `THIRD_PARTY_NOTICES.md`. Replace all
names, identifiers, and domains with stable synthetic examples that cannot be
mapped back to a real person, tenant, customer, or provider account.

Every new provider quirk requires a positive test for the selected profile and
a negative leakage test for `StrictRfc` or unaffected profiles. Document a
flow as validated only when it was actually exercised or is represented by
accepted public evidence. Certification, marketplace, or gallery status may be
claimed only after the official provider process is complete and the evidence
can be cited without exposing private deployment information.

See `THIRD_PARTY_NOTICES.md` for the MIT license text.
