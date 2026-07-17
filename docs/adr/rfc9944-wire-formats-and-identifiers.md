# RFC 9944 wire formats and identifiers

## Status

Proposed

## Context

Several RFC 9944 attributes have incomplete or conflicting lexical
descriptions. Adding stricter parsing without an incorporated source could
reject interoperable input; accepting arbitrary strings would miss explicit
RFC constraints.

This record covers A-13, A-14, A-18, A-19, A-21, and A-26.

## Options

1. Validate only constraints stated directly in RFC 9944 and gate any stricter
   external-profile interpretation.
2. Infer common encodings and ranges from examples.
3. Accept all strings and delegate every check.

## Decision

Use option 1, subject to human Gate A approval.

- A-13: for DPP `bootstrapKey`, validate only required presence and textual
  lengths 80, 96, or 120. Alphabet, padding, decode, DER/SPKI container, and
  curve/method coherence stay blocked until exact DPP 3.0 sections are reviewed
  and approved.
- A-14: do not implement `classChannel` parsing or numeric ranges until an exact
  DPP source mapping is approved. The provisional `u8/u16` proposal is not a
  decision.
- A-18: propose the eight-colon-octet EUI-64 form shown in the body example,
  rather than BLE's six-octet form or Appendix B's unseparated hex.
- A-19: propose SCIM String values containing absolute URIs for control and
  telemetry endpoints. Schemes are deployment-policy controlled and are not
  restricted to HTTP; `mqtts` remains valid in principle.
- A-21: interpret `applications.value` as matching EndpointApp `id`, not a
  nonexistent `$id`. Validate UUID syntax and exact target identity without
  inheriting `id` metadata.
- A-26: propose counting Unicode scalar values for the 500-character
  `clientToken` limit. Bytes and grapheme clusters remain alternatives for Gate
  A review.

## Consequences

DPP decoding and class/channel enforcement remain STOP gates. Phase 0 records
their absence rather than choosing a crypto representation or adding a
dependency. Zigbee, endpoint URI, UUID, and token-limit behavior also remains
unimplemented until Gate A.
