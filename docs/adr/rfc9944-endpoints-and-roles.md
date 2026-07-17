# RFC 9944 endpoints and application roles

## Status

Proposed

## Context

RFC 9944 describes EndpointApp as control and/or telemetry while
`applicationType` carries one canonical role. It also recommends conventional
collection endpoints but permits justified deviations.

This record covers A-25 and A-30.

## Options

1. Allow a single EndpointApp to encode both roles with an undocumented third
   value.
2. Represent one role per EndpointApp and use two resources when an application
   performs both.
3. Treat the field as advisory free text.

For collection endpoints, either use the RFC's recommended `/Devices` and
`/EndpointApps` defaults or expose arbitrary routes without documenting the
interoperability cost.

## Decision

Subject to human Gate A approval:

- A-25: use one EndpointApp resource per canonical role. A deployment creates
  two resources when the same software performs control and telemetry.
- A-30: default to `/Devices` and `/EndpointApps`. Any deviation requires a
  separate accepted ADR naming the interoperability reason, and discovery must
  publish exactly the mounted endpoints.

## Consequences

No new role token or endpoint configuration API is introduced. These proposals
do not authorize ResourceType or routing implementation before Gate A and the
shared RFC 7643/7644 prerequisites.
