# Vendor Flow Validation

## Current Claim Level

Vendor support in this crate means compatibility hooks and fixture-backed
normalization. It does not mean end-to-end provider interoperability, live tenant
validation, marketplace publication, or provider certification.

The current coverage proves that selected provider-shaped payloads can be
normalized before strict SCIM parsing and validation. Routing, authentication,
authorization, persistence, provisioning job behavior, retries, delivery, and
provider-specific deployment setup remain adapter responsibilities.

## Sanitization Rules

Future real-flow fixtures must be sanitized before they are committed:

- Minimize each fixture to the smallest payload that proves a provider quirk.
- Remove bearer tokens, API tokens, tenant identifiers, customer identifiers,
  private URLs, email addresses tied to real people, trace IDs, and service-owned
  secrets.
- Replace identifiers with stable synthetic examples that cannot be mapped back
  to a real person, tenant, customer, or provider account.
- Record provider, flow, endpoint shape, and capture or source date in
  `fixtures/vendors/README.md` metadata.
- Include a negative leakage test when the behavior is opt-in, proving unrelated
  profiles and strict RFC behavior do not receive the compatibility hook.

## Provider Matrix

| Provider | Fixture-backed normalization | Synthetic doc-derived fixtures | Real create flow | Real update flow | Real deactivate/delete flow | Real group membership flow | Certification/gallery status |
|---|---|---|---|---|---|---|---|
| Microsoft Entra | Null multi-valued array normalization and string `primary` coercion under `MicrosoftEntra`; PATCH replace variants covered by fixtures | Yes | Not validated | Not validated | Not validated | Not validated | Not certified; gallery status not validated |
| Okta | No confirmed lossy normalization; `Okta` profile is currently a no-op with fixture coverage for RFC-shaped payloads | Yes | Not validated | Not validated | Not validated | Not validated | Not certified; gallery status not validated |
| OneLogin | No confirmed lossy normalization; `OneLogin` profile is currently a no-op with fixture coverage for RFC-shaped payloads | Yes | Not validated | Not validated | Not validated | Not validated | Not certified; gallery status not validated |
| Google Workspace | No confirmed provider quirk; `GoogleWorkspace` profile is currently a documented no-op | No | Not validated | Not validated | Not validated | Not validated | Not certified; gallery status not validated |
| JumpCloud | Null multi-valued array normalization through `Custom(name)` fixture coverage | No | Not validated | Not validated | Not validated | Not validated | Not certified; gallery status not validated |

## Microsoft Entra

The `MicrosoftEntra` compatibility profile is fixture-backed for two
normalization behaviors: null multi-valued arrays become empty arrays, and
string `primary` values in multi-valued attributes are coerced to booleans.
Synthetic PATCH fixtures cover documented legacy and SCIM job replace shapes.

No live Microsoft Entra create, update, deactivate/delete, or group membership
flow has been validated in this repository. Do not describe this coverage as
Microsoft certification or gallery readiness.

## Okta

The `Okta` compatibility profile is currently a no-op normalizer. Existing
fixtures cover RFC-shaped user, group, and group-membership PATCH examples
derived from public Okta documentation.

No live Okta create, update, deactivate/delete, or group membership flow has
been validated in this repository. Do not describe this coverage as Okta
certification or app catalog readiness.

## OneLogin

The `OneLogin` compatibility profile is currently a no-op normalizer. Existing
fixtures cover RFC-shaped custom user fields and group-membership examples
derived from public OneLogin documentation.

No live OneLogin create, update, deactivate/delete, or group membership flow has
been validated in this repository. Do not describe this coverage as OneLogin
certification or marketplace readiness.

## Google Workspace

The `GoogleWorkspace` compatibility profile is currently a documented no-op.
No source-backed Google Workspace payload deviation is encoded in this crate.

No live Google Workspace create, update, deactivate/delete, or group membership
flow has been validated in this repository. Do not describe this coverage as
Google Workspace certification or marketplace readiness.

## JumpCloud

JumpCloud-shaped copied fixtures from the `scim_v2` test corpus exercise null
multi-valued array normalization through `CompatibilityProfile::Custom(_)`.
There is no first-class `JumpCloud` profile.

No live JumpCloud create, update, deactivate/delete, or group membership flow has
been validated in this repository. Do not describe this coverage as JumpCloud
certification or catalog readiness.

## Fixture Intake Checklist

Before adding any future real-flow fixture:

- Confirm the fixture source is public and license-compatible, or confirm that a
  captured payload has been sanitized and approved for publication.
- Minimize the fixture to the provider-specific behavior being tested.
- Remove bearer tokens, API tokens, tenant identifiers, customer identifiers,
  private URLs, email addresses tied to real people, trace IDs, and service-owned
  secrets.
- Replace all identifiers, names, and domains with stable synthetic examples.
- Record provider, flow, endpoint shape, date, source type, and attribution in
  `fixtures/vendors/README.md`.
- Add a positive test for the selected compatibility profile.
- Add a negative leakage test for strict RFC behavior or unaffected profiles
  when the behavior is opt-in.
- Update this document's provider matrix from `Not validated` only for flows
  that were actually run or represented by accepted public evidence.

## Certification Boundaries

This repository does not claim provider certification, provider marketplace
approval, provider gallery publication, or live tenant interoperability for
Microsoft Entra, Okta, OneLogin, Google Workspace, or JumpCloud.

Provider certification or gallery status may be documented only after the
official provider process is completed and the evidence can be referenced
without exposing secrets, tenant identifiers, customer identifiers, or private
deployment details.

## Follow-Up Gaps

- Add sanitized real-flow fixtures for create, update, deactivate/delete, and
  group membership flows when live validation is available.
- Add provider-specific negative leakage tests for any new opt-in compatibility
  hook.
- Attribute any copied public fixture in `THIRD_PARTY_NOTICES.md`.
- Keep compatibility wording aligned with implemented fixture-backed behavior,
  not intended adapter behavior or provider certification goals.
