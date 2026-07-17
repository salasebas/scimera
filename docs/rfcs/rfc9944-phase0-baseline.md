# RFC 9944 Phase 0 baseline

## Purpose and scope

This tracked artifact makes the Phase 0 standards, decisions, inventory, and
adversarial baseline reviewable without relying on ignored local planning
files. Phase 0 changes no production behavior. Device, EndpointApp, their
extensions, registry/catalog integration, and operation support remain absent.

Green repository checks establish only that the candidate documentation and
pending test infrastructure do not regress existing behavior. They do not mean
that RFC 9944 is supported.

## Reproducible baseline

- Baseline commit: `2d3bb2a5ad49c9f29a48aacdb4fa0c9445010abc`
- Review-remediation base: `7ac75cd0b04e6abae5fcf89a931c55f1b68b9923`
- Captured at: `2026-07-17T05:35:38Z`
- Workspace state at start: clean, detached HEAD in an existing linked worktree
- Inventory stage: `candidate`
- Source manifest: `non-exhaustive`
- Overall coverage: `missing`
- Independent review: `not-started`

## Tool versions

| Tool | Version |
|---|---|
| rustc | `rustc 1.94.0 (4a4ef493e 2026-03-02)` |
| cargo | `cargo 1.94.0 (85eff7c80 2026-01-15)` |
| cargo-nextest | `cargo-nextest 0.9.136 (1d5bf1ec9 2026-05-16)` |
| Python | `Python 3.14.4` |
| Git | `git version 2.50.1 (Apple Git-155)` |
| Node.js | `v24.13.1` |
| ripgrep | `ripgrep 15.1.0` |

## Executed Phase 0 checklist

1. Six Proposed ADRs cover every A-01 through A-36 ambiguity exactly once.
2. Local, unsubmitted errata proposals cover body/table/appendix conflicts and
   the incorrect IANA endpointAppsExt section link.
3. Every legacy candidate row is reconciled to one or more canonical cards;
   composite duties are split where independent enforcement is required, and
   each card carries its own keyword and applicability context.
4. A non-exhaustive candidate source manifest records exact RFC Editor
   locators; no unofficial source or invented Errata ID is included.
5. Five pending SchemaValidate cases preserve future-red Device, EndpointApp,
   certificateInfo singularity, local A-28 empty-object policy, and Zigbee
   targets without making normal CI fail. Two active RFC 7643 User controls
   prove that the corpus runner actually uses strict validation.
6. Focused checks and the complete standards/protocol workspace gate are
   recorded below. No production behavior, public API, dependency, or support
   claim is added.

## Proposed ADR coverage index

Every ambiguity appears exactly once in this index. Every ADR remains
`Proposed`; human Gate A is required before it can govern behavior.

| Proposed ADR | Ambiguities |
|---|---|
| [rfc9944-source-hierarchy-and-editorial-conflicts.md](../adr/rfc9944-source-hierarchy-and-editorial-conflicts.md) | A-01, A-02, A-03, A-04, A-16, A-23, A-35, A-36 |
| [rfc9944-schema-metadata-and-lifecycle.md](../adr/rfc9944-schema-metadata-and-lifecycle.md) | A-06, A-15, A-20, A-22, A-24, A-31, A-32, A-33 |
| [rfc9944-ble-pairing-and-nesting.md](../adr/rfc9944-ble-pairing-and-nesting.md) | A-07, A-08, A-09, A-10, A-11, A-12 |
| [rfc9944-wire-formats-and-identifiers.md](../adr/rfc9944-wire-formats-and-identifiers.md) | A-13, A-14, A-18, A-19, A-21, A-26 |
| [rfc9944-authentication-secrets-and-trust.md](../adr/rfc9944-authentication-secrets-and-trust.md) | A-05, A-17, A-27, A-28, A-29, A-34 |
| [rfc9944-endpoints-and-roles.md](../adr/rfc9944-endpoints-and-roles.md) | A-25, A-30 |

## STOP gates

- Human Gate A must approve the candidate inventory and consequential wire/API
  interpretations before any Phase 1 or later behavior.
- A-05 remains blocked for certificate container/chain form and trust-anchor
  scope.
- A-06 remains blocked because RFC 9944 requires a present JSON null while
  RFC 7643 Section 2.5 treats null and an unassigned attribute equivalently.
  Neither wire interpretation is selected.
- A-08 remains blocked between incompatible BLE pairing nesting shapes.
- A-12 remains blocked on warning versus validation for lowercase IRK guidance.
- A-28 remains a local, non-RFC empty-certificate policy proposal gated by the
  authentication ADR; it is not a canonical RFC obligation.
- A-13 remains blocked on DPP alphabet, padding, decoding, DER/SPKI, and
  curve/method coherence until exact DPP text is approved.
- A-14 remains blocked on class/channel grammar and ranges until exact DPP text
  is approved.
- A-02, A-03, A-04, A-07, A-15, A-16, A-18, A-19, A-20, A-21, A-23, A-26,
  A-29, A-35, and A-36 remain Proposed interpretations, not implementation
  authority.
- Later work also waits for shared RFC 7643 constraints/catalog/lifecycle and
  RFC 7644 resolver, URI, projection, and dispatcher prerequisites.
- A new dependency, accepted ADR, external errata submission, reviewer identity,
  or production behavior requires separate approval and is outside Phase 0.

## Adversarial future-red baseline

The conformance runner has 43 fixture inclusion sites: 42 entries in its
explicit top-level case list plus the existing nested vendor-patch fixture.
Its `schema-validate` path uses `ValidationMode::Strict`; an active valid User
and an active User missing required `userName` form a positive/negative RFC
7643 control pair. Five future-red cases remain `pending: true` and are skipped
in normal CI: four navigate RFC 9944 obligations and one navigates the local
A-28 policy. The minimal Device and EndpointApp cases were temporarily
activated during baseline capture and run against `SchemaRegistry::scim_v2()`.
The exact nonzero result is recorded in the verification table, after which
both fixtures were restored to pending.

The cases are navigation only:

- [minimal Device](../../fixtures/conformance/rfc9944_device_minimal_pending.json)
  maps to `rfc9944-3.1-003`;
- [minimal EndpointApp](../../fixtures/conformance/rfc9944_endpoint_app_minimal_pending.json)
  maps to `rfc9944-6.2-001`;
- [singular certificateInfo](../../fixtures/conformance/rfc9944_certificate_info_singular_pending.json)
  maps to `rfc9944-6.3.1-001` and A-03, and remains Gate A gated;
- [empty certificateInfo local policy](../../fixtures/conformance/rfc9944_certificate_info_empty_local_policy_pending.json)
  maps only to A-28 and the authentication ADR; it is not an RFC card;
- [Zigbee EUI-64](../../fixtures/conformance/rfc9944_zigbee_eui64_pending.json)
  maps to `rfc9944-7.5.1-001` and remains Gate A gated.

The five pending cases are not active conformance evidence. The two active
strict User controls are evidence only for the RFC 7643 validation path and do
not promote RFC 9944 coverage.

## Verification results

| Command | Result |
|---|---|
| Temporarily active minimal Device case: `RUSTC_WRAPPER= cargo test --all-features --test conformance_corpus -- --nocapture` | Expected nonzero exit `101`; failed with `unknown schema urn:ietf:params:scim:schemas:core:2.0:Device`; restored to `pending: true` |
| Temporarily active minimal EndpointApp case: `RUSTC_WRAPPER= cargo test --all-features --test conformance_corpus -- --nocapture` | Expected nonzero exit `101`; failed with `unknown schema urn:ietf:params:scim:schemas:core:2.0:EndpointApp`; restored to `pending: true` |
| Strict corpus with pending future-red cases: `RUSTC_WRAPPER= cargo test --all-features --test conformance_corpus -- --nocapture` | passed; 1 integration test passed, 43 fixture include sites were compiled (42 top-level cases plus the nested vendor fixture), and 5 future-red cases were skipped as pending |
| `RUSTC_WRAPPER= cargo fmt --all --check` | passed |
| `RUSTC_WRAPPER= cargo clippy --workspace --all-targets --all-features -- -D warnings` | passed |
| `RUSTC_WRAPPER= cargo check --workspace --no-default-features` | passed |
| `RUSTC_WRAPPER= cargo check --workspace --all-features` | passed |
| `RUSTC_WRAPPER= cargo nextest run --workspace --all-features` | passed; 520 tests passed |
| `RUSTC_WRAPPER= cargo test --workspace --doc --all-features` | passed; 2 doc tests passed |
| `RUSTC_WRAPPER= cargo test -p scimera --examples --all-features` | passed |
| `RUSTC_WRAPPER= cargo doc --workspace --all-features --no-deps` | passed |
| `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` | passed; 72 tests passed |
| `python3 scripts/check_rfc_traceability.py` | passed |
| `RUSTC_WRAPPER= python3 scripts/generate_public_api_reference.py --check` | passed |

## Legacy-to-canonical reconciliation

Every legacy candidate is represented below. A one-to-many mapping means the
legacy row combined independently testable duties or pseudo-keywords. The
keyword column makes the legacy level-to-card reconciliation explicit.
The table contains 113 legacy rows and maps to 161 canonical cards. The
canonical level distribution is: 1 definition, 6 may, 3 must-not, 49 must,
7 should, and 95 unkeyed-normative. The 41 lowercase table labels previously
rendered as uppercase `REQUIRED`/`OPTIONAL` now map to `NONE`; seven genuine
incorporated uppercase labels retain their source keywords.

| Legacy candidate | Canonical card(s) | Keyword mapping | Disposition |
|---|---|---|---|
| `9944-1-001` | `rfc9944-1-001` | `NONE` | candidate; migrated |
| `9944-1-002` | `rfc9944-1-002` | `NONE` | candidate; migrated |
| `9944-1.2-001` | `rfc9944-1.2-001` | `NONE` | candidate; migrated |
| `9944-1.3-001` | `rfc9944-1.3-001` | `NONE` | candidate; migrated |
| `9944-1.3-002` | `rfc9944-1.3-002` | `NONE` | candidate; migrated |
| `9944-1.4-001` | `rfc9944-1.4-001` | `NONE` | candidate; migrated |
| `9944-1.5-001` | `rfc9944-1.5-001` | `NONE` | candidate; migrated |
| `9944-2-001` | `rfc9944-2-001` | `NONE` | candidate; migrated |
| `9944-2.1-001` | `rfc9944-2.1-001`, `rfc9944-2.1-002` | `NONE`, `MUST` | candidate; split into independent duties |
| `9944-2.1-002` | `rfc9944-2.1-003`, `rfc9944-2.1-004` | `NONE`, `MUST NOT` | candidate; split into independent duties |
| `9944-2.1-003` | `rfc9944-2.1-005` | `MUST` | candidate; migrated |
| `9944-2.1-004` | `rfc9944-2.1-006`, `rfc9944-2.1-007` | `NONE`, `SHALL` | candidate; split into independent duties |
| `9944-2.1-005` | `rfc9944-2.1-008`, `rfc9944-2.1-009` | `MUST`, `MUST` | candidate; split into independent duties |
| `9944-2.1-006` | `rfc9944-2.1-010` | `MUST` | candidate; migrated |
| `9944-2.1-007` | `rfc9944-2.1-011` | `MUST` | candidate; migrated |
| `9944-2.1-008` | `rfc9944-2.1-012`, `rfc9944-2.1-013` | `NONE`, `MUST` | candidate; split into independent duties |
| `9944-3-001` | `rfc9944-3-001` | `NONE` | candidate; migrated |
| `9944-3.1-001` | `rfc9944-3.1-001`, `rfc9944-3.1-002` | `NONE`, `SHOULD` | candidate; split into independent duties |
| `9944-3.1-002` | `rfc9944-3.1-003` | `NONE` | candidate; migrated |
| `9944-3.1-003` | `rfc9944-3.1-004`, `rfc9944-3.1-005` | `NONE`, `MAY` | candidate; split into independent duties |
| `9944-3.1-004` | `rfc9944-3.1-006`, `rfc9944-3.1-007` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-3.1-005` | `rfc9944-3.1-008` | `NONE` | candidate; migrated |
| `9944-3.1-006` | `rfc9944-3.1-009` | `NONE` | candidate; migrated |
| `9944-3.1-007` | `rfc9944-3.1-010` | `NONE` | candidate; migrated |
| `9944-3.1-008` | `rfc9944-3.1-011`, `rfc9944-3.1-012`, `rfc9944-3.1-013` | `NONE`, `SHOULD`, `MAY` | candidate; split into independent duties |
| `9944-4-001` | `rfc9944-4-001` | `MUST` | candidate; migrated |
| `9944-4-002` | `rfc9944-4-002` | `NONE` | candidate; migrated |
| `9944-5-001` | `rfc9944-5-001` | `NONE` | candidate; migrated |
| `9944-6-001` | `rfc9944-6-001` | `NONE` | candidate; migrated |
| `9944-6.1-001` | `rfc9944-6.1-001`, `rfc9944-6.1-002` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-6.2-001` | `rfc9944-6.2-001`, `rfc9944-6.2-002` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-6.2-002` | `rfc9944-6.2-003`, `rfc9944-6.2-004` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-6.2-003` | `rfc9944-6.2-005`, `rfc9944-6.2-006`, `rfc9944-6.2-007` | `NONE`, `NONE`, `NONE` | candidate; split into independent duties |
| `9944-6.2-004` | `rfc9944-6.2-008` | `NONE` | candidate; migrated |
| `9944-6.2-005` | `rfc9944-6.2-009` | `NONE` | candidate; migrated |
| `9944-6.3-001` | `rfc9944-6.3.1-001` | `NONE` | candidate; migrated |
| `9944-6.3-002` | `rfc9944-6.3.1-002`, `rfc9944-6.3.1-003` | `NONE`, `MUST` | candidate; split into independent duties |
| `9944-6.3-003` | `rfc9944-6.3.1-004`, `rfc9944-6.3.1-005` | `NONE`, `SHALL` | candidate; split into independent duties |
| `9944-6.3-004` | `rfc9944-6.3.1-006` | `NONE` | candidate; migrated |
| `9944-6.3-005` | `rfc9944-6.3.1-007` | `MUST` | candidate; migrated |
| `9944-6.3-006` | `rfc9944-6.3.1-008`, `rfc9944-6.3.1-009` | `NONE`, `MUST` | candidate; split into independent duties |
| `9944-6.3-007` | `rfc9944-6.3.1-010` | `MUST` | candidate; migrated |
| `9944-6.3-008` | `rfc9944-6.3.1-011` | `NONE` | candidate; migrated |
| `9944-7-001` | `rfc9944-7-001`, `rfc9944-7-002` | `MUST`, `NONE` | candidate; split into independent duties |
| `9944-7-002` | `rfc9944-7-003` | `NONE` | candidate; migrated |
| `9944-7-003` | `rfc9944-7-004` | `NONE` | candidate; migrated |
| `9944-7-004` | `rfc9944-7-005` | `NONE` | candidate; migrated |
| `9944-7-005` | `rfc9944-7-006` | `MUST` | candidate; migrated |
| `9944-9-001` | `rfc9944-9.1-001` | `NONE` | candidate; migrated |
| `9944-9-002` | `rfc9944-9.1-002` | `NONE` | candidate; migrated |
| `9944-9-003` | `rfc9944-9.2-001` | `NONE` | candidate; migrated |
| `9944-9-004` | `rfc9944-9.2-002` | `NONE` | candidate; migrated |
| `9944-9-005` | `rfc9944-9.2-003` | `NONE` | candidate; migrated |
| `9944-9-006` | `rfc9944-9.2-004` | `NONE` | candidate; migrated |
| `9944-9-007` | `rfc9944-9.2-005` | `NONE` | candidate; migrated |
| `9944-9-008` | `rfc9944-9.2-006` | `NONE` | candidate; migrated |
| `9944-9-009` | `rfc9944-9.2-007` | `NONE` | candidate; migrated |
| `9944-9-010` | `rfc9944-9.2-008` | `NONE` | candidate; migrated |
| `9944-9-011` | `rfc9944-9.2-009` | `NONE` | candidate; migrated |
| `9944-9-012` | `rfc9944-9.2-010` | `NONE` | candidate; migrated |
| `9944-7.1-001` | `rfc9944-7.1.1-001` | `NONE` | candidate; migrated |
| `9944-7.1-002` | `rfc9944-7.1.1-002` | `NONE` | candidate; migrated |
| `9944-7.1-003` | `rfc9944-7.1.1-003`, `rfc9944-7.1.1-004` | `NONE`, `MUST NOT` | candidate; split into independent duties |
| `9944-7.1-004` | `rfc9944-7.1.1-005`, `rfc9944-7.1.1-006` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-7.1-005` | `rfc9944-7.1.1-007` | `NONE` | candidate; migrated |
| `9944-7.1-006` | `rfc9944-7.1.2-001` | `NONE` | candidate; migrated |
| `9944-7.1-007` | `rfc9944-7.1.2-002` | `NONE` | candidate; migrated |
| `9944-7.1-008` | `rfc9944-7.1.3-001`, `rfc9944-7.1.3-007` | `NONE`, `NONE` | candidate; split into shape and no-attribute semantics |
| `9944-7.1-009` | `rfc9944-7.1.3-002` | `NONE` | candidate; migrated |
| `9944-7.1-010` | `rfc9944-7.1.3-003` | `NONE` | candidate; migrated |
| `9944-7.1-011` | `rfc9944-7.1.3-004` | `NONE` | candidate; migrated |
| `9944-7.1-012` | `rfc9944-7.1.3-005` | `NONE` | candidate; migrated |
| `9944-7.1-013` | `rfc9944-7.1.3-006` | `NONE` | candidate; migrated |
| `9944-7.2-001` | `rfc9944-7.2.1-001` | `NONE` | candidate; migrated |
| `9944-7.2-002` | `rfc9944-7.2.1-002` | `NONE` | candidate; migrated |
| `9944-7.2-003` | `rfc9944-7.2.1-003` | `NONE` | candidate; migrated |
| `9944-7.2-004` | `rfc9944-7.2.1-004` | `NONE` | candidate; migrated |
| `9944-7.2-005` | `rfc9944-7.2.2-001` | `NONE` | candidate; migrated |
| `9944-7.2-006` | `rfc9944-7.2.2-002` | `NONE` | candidate; migrated |
| `9944-7.3-001` | `rfc9944-7.3.1-001` | `NONE` | candidate; migrated |
| `9944-7.3-002` | `rfc9944-7.3.1-002` | `NONE` | candidate; migrated |
| `9944-7.4-001` | `rfc9944-7.4.1-001` | `MUST` | candidate; migrated |
| `9944-7.4-002` | `rfc9944-7.4.1-002` | `NONE` | candidate; migrated |
| `9944-7.5-001` | `rfc9944-7.5.1-001` | `NONE` | candidate; migrated |
| `9944-7.5-002` | `rfc9944-7.5.2-001` | `NONE` | candidate; migrated |
| `9944-7.6-001` | `rfc9944-7.6.1-001` | `NONE` | candidate; migrated |
| `9944-7.6-002` | `rfc9944-7.6.1-002`, `rfc9944-7.6.1-003`, `rfc9944-7.6.1-004` | `NONE`, `NONE`, `NONE` | candidate; split into metadata, omission, and separate-arrangements duties |
| `9944-7.6-003` | `rfc9944-7.6.2-001` | `NONE` | candidate; migrated |
| `9944-7.6-004` | `rfc9944-7.6.2-002` | `NONE` | candidate; migrated |
| `9944-7.6-005` | `rfc9944-7.6.2-003` | `NONE` | candidate; migrated |
| `9944-8-001` | `rfc9944-8-001` | `MUST` | candidate; migrated |
| `9944-8.1-001` | `rfc9944-8.1.1-001` | `NONE` | candidate; migrated |
| `9944-8.1-002` | `rfc9944-8.1.1-002` | `SHOULD` | candidate; migrated |
| `9944-8.2-001` | `rfc9944-8.2-001` | `RECOMMENDED` | candidate; migrated |
| `9944-8.3-001` | `rfc9944-8.3-001` | `SHOULD` | candidate; migrated |
| `9944-8.4-001` | `rfc9944-8.4-001` | `RECOMMENDED` | candidate; migrated |
| `9944-8.5-001` | `rfc9944-8.5-001` | `MUST` | candidate; migrated |
| `9944-8.5-002` | `rfc9944-8.5-002`, `rfc9944-8.5-003` | `NONE`, `NONE` | candidate; split into independent duties |
| `9944-8.6-001` | `rfc9944-8.6-001` | `SHOULD` | candidate; migrated |
| `9944-10-001` | `rfc9944-1.4-002`, `rfc9944-1.4-003`, `rfc9944-1.4-004`, `rfc9944-1.4-005`, `rfc9944-1.4-006`, `rfc9944-1.4-007` | `MUST`, `MUST`, `MUST`, `MUST`, `MUST`, `MUST NOT` | candidate; split into independent duties |
| `9944-10-002` | `rfc9944-2.1-014`, `rfc9944-2.1-015`, `rfc9944-2.1-016` | `MUST`, `MUST`, `SHALL` | candidate; split into independent duties |
| `9944-10-003` | `rfc9944-2-002`, `rfc9944-2-003`, `rfc9944-2-004` | `REQUIRED`, `REQUIRED`, `REQUIRED` | candidate; split into independent duties |
| `9944-10-004` | `rfc9944-1-003`, `rfc9944-1-004`, `rfc9944-1-005`, `rfc9944-1-006` | `MUST`, `MUST`, `MUST`, `MUST` | candidate; split into independent duties |
| `9944-10-005` | `rfc9944-1-007`, `rfc9944-1-008` | `OPTIONAL`, `MUST` | candidate; split into independent duties |
| `9944-10-006a` | `rfc9944-1-009`, `rfc9944-1-010` | `MUST`, `MUST` | candidate; split into independent duties |
| `9944-10-006b` | `rfc9944-1-011`, `rfc9944-1-012`, `rfc9944-1-013` | `MUST`, `MUST`, `MUST` | candidate; split into independent duties |
| `9944-10-007` | `rfc9944-1-014`, `rfc9944-1-015` | `REQUIRED`, `NONE` | candidate; split into independent duties |
| `9944-10-008` | `rfc9944-1-016`, `rfc9944-1-017` | `OPTIONAL`, `MUST` | candidate; split into independent duties |
| `9944-10-009` | `rfc9944-2.1-017`, `rfc9944-2.1-018`, `rfc9944-2.1-019`, `rfc9944-2.1-020` | `OPTIONAL`, `MUST`, `MUST`, `MUST` | candidate; split into independent duties |
| `9944-10-010` | `rfc9944-6.3.1-012`, `rfc9944-6.3.1-013`, `rfc9944-6.3.1-014` | `MUST`, `MUST`, `MUST` | candidate; split into independent duties |
| `9944-10-011` | `rfc9944-6.3.1-004`, `rfc9944-6.3.1-017` | `NONE`, `MUST` | candidate; reconciled to the existing representation card plus trust validation |
| `9944-10-012` | `rfc9944-3.1-014` | `MAY` | candidate; migrated |
| `9944-10-013` | `rfc9944-7-007` | `NONE` | candidate; migrated |

## Unresolved risks

- The candidate source manifest is intentionally non-exhaustive and has no
  independent reviewer or digest.
- External Bluetooth, DPP, FDO, and Zigbee references have not been elevated
  into RFC 9944 Source locators; their incorporation boundaries remain notes
  and Proposed decisions until exact human review.
- Pending corpus cases prove only the current absence of registered RFC 9944
  schemas. They do not validate the later metadata, lifecycle, security, or
  adapter behavior.
