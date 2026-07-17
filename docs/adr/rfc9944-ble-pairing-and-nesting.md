# RFC 9944 BLE pairing and nesting

## Status

Proposed

## Context

The BLE extension combines nested pairing schemas with cross-field rules and
text that does not fully specify their shape. In particular, Section 7.1.3
says the pairing extensions contain common attributes although the examples
nest them under BLE and RFC 7643 restricts complex subattributes.

This record covers A-07, A-08, A-09, A-10, A-11, and A-12.

## Options

1. Treat pairing schemas as ordinary top-level resources with common
   attributes.
2. Treat them as nested BLE objects without common attributes.
3. Preserve both shapes as test candidates and approve neither until the
   conflict is resolved.

## Decision

Use option 3 for A-08. Human Gate A must select a standards interpretation,
ideally following published errata, before production behavior.

The remaining proposals are:

- A-07: keep the declared Integer type for PassKey. If approved, constrain it
  to `100000..=999999`; leading-zero six-digit values cannot be represented and
  remain an errata candidate rather than an undocumented String conversion.
- A-09: pairingNull is represented by the presence of an empty object and its
  URN in `pairingMethods`; no numeric filter semantics are invented.
- A-10: propose exact set correspondence between unique `pairingMethods` URNs
  and present registered pairing objects. This cross-field biconditional is not
  explicit enough to implement without Gate A.
- A-11: keep the explicit `isRandom=false` default, the address-form
  classifications, the unsupported non-resolvable-private form, and the
  uppercase prohibition on combining IRK with
  `separateBroadcastAddress`. Do not infer the reverse rule IRK ⇒
  `isRandom=true`.
- A-12: do not elevate lowercase “should only” for IRK to a validation error.
  That lowercase sentence is the only source for relating IRK presence back to
  `isRandom`; Gate A must choose warning, default policy, or validation after
  review.

## Consequences

No pairing schema shape is implemented in Phase 0. Pending fixtures may capture
both candidates, but neither can be activated as passing conformance evidence.
Future BLE work needs cross-field hooks and explicit operation-aware immutable
validation.
