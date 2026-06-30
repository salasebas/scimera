# Vendor Fixtures

These fixtures are kept as compatibility fixtures for `scim-rs`. They are
minimal and contain no bearer tokens, customer identifiers, or service-owned
secrets.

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
- `entra_patch_legacy_replace.json`
- `entra_patch_scim_job_replace.json`
- `onelogin_user_custom_fields.json`
- `onelogin_group_membership.json`

`GoogleWorkspace` is covered by an explicit no-op profile test instead of a
fixture because no source-backed payload deviation is currently encoded.

Selected vendor fixtures are also referenced by the conformance corpus under
`fixtures/conformance/` to keep cross-feature protocol regressions in one
runner.

See `THIRD_PARTY_NOTICES.md` for the MIT license text.
