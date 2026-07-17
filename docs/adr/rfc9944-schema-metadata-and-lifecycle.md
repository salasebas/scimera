# RFC 9944 schema metadata and lifecycle contexts

## Status

Proposed

## Context

RFC 9944 relies on SCIM metadata while also describing constraints that the
current SCIM wire metadata cannot express. Required read-only values have
different lifecycle rules for request input, stored state, and response.
Manufacturer and enterprise uniqueness labels are not valid RFC 7643
`Schema.uniqueness` values.

This record covers A-06, A-15, A-20, A-22, A-24, A-31, A-32, and A-33.

## Options

1. Force every rule into RFC 7643 Schema metadata, even when that emits invalid
   wire tokens or makes valid create requests impossible.
2. Keep RFC 7643 wire metadata valid and model additional constraints in typed
   internal metadata, operation contexts, and adapter contracts.
3. Omit constraints that the Schema representation cannot express.

## Decision

Use option 2, subject to human Gate A approval.

- A-06: leave Just Works `key` blocked. RFC 9944 describes a required attribute
  whose value is JSON `null`, while RFC 7643 Section 2.5 says a null value and
  an unassigned attribute are equivalent and clients may omit unassigned
  attributes. Gate A must select and justify one wire interpretation; neither
  candidate is implementation authority.
- A-15: retain BLE/DPP `Manufacturer` scope only as internal metadata and an
  adapter contract. Do not serialize it as `Schema.uniqueness`, and do not map
  it to `server`. The exact valid wire value remains Gate A gated; `none` is
  only a proposal. Ethernet MAB remains body Table 5 `None`; Appendix A.6's
  `Manufacturer` value is a separate editorial conflict, not policy authority.
- A-20: apply the same separation to endpoint `Enterprise` scope. Do not claim
  server-wide uniqueness. The exact valid wire representation remains gated.
- A-22: require `applications.$ref` in stored state and responses. Following
  RFC 7644 Sections 3.3 and 3.5.1, Create and Replace accept then ignore a
  client-supplied read-only value before persistence. The server derives the
  reference from `value` for new state and preserves or re-derives it for
  replacement state; the client value never owns persisted state.
- A-24: add a separate minimum-cardinality constraint for non-empty
  `applications`; `multivalued=true` and `required=true` alone are insufficient.
- A-31: separate the internal IANA applicability catalog from published
  `ResourceType.schemaExtensions`; Device discovery does not list the ten
  server-related schemas.
- A-32: do not apply `caseExact` to the complex `groups` container. Reuse the
  RFC 7643 `User.groups` subattribute metadata.
- A-33: interpret “only one attribute is required” as one Device-specific
  attribute (`active`); common server-owned `id` and `meta` still follow their
  request/state/response contexts.

## Consequences

Future work needs typed create, replace, stored-state, and response validation
contexts plus an applicability catalog. Generic registry support is not
RFC 9944 support. A-06 is an explicit STOP gate, not a nullable/const
implementation choice. Gate A must approve all wire representations before
schema metadata is implemented.
