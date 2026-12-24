# Architecture decision records

ADRs record consequential decisions that had real alternatives and durable
trade-offs. No current project document was honestly an ADR, so this directory
does not invent historical decisions. Add a new record only when a decision
meets that bar.

Copy this template into a descriptively named Markdown file:

```markdown
# Decision title

## Status

Proposed | Accepted | Superseded

## Context

What forces a decision, and which constraints matter?

## Options

1. Option and trade-offs.
2. Option and trade-offs.

## Decision

What was selected and why?

## Consequences

What becomes easier, harder, required, or intentionally unsupported?
```

## RFC 9944 proposals

Device support does not exist yet. These proposals record the questions to
settle first. None is accepted.

- [Authentication, secrets, and trust](rfc9944-authentication-secrets-and-trust.md)
- [BLE pairing and nesting](rfc9944-ble-pairing-and-nesting.md)
- [Endpoints and application roles](rfc9944-endpoints-and-roles.md)
- [Schema metadata and lifecycle contexts](rfc9944-schema-metadata-and-lifecycle.md)
- [Source hierarchy and editorial conflicts](rfc9944-source-hierarchy-and-editorial-conflicts.md)
- [Wire formats and identifiers](rfc9944-wire-formats-and-identifiers.md)
