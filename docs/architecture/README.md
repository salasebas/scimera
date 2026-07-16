# Architecture

Architecture documents record durable crate boundaries and cross-domain
invariants. They answer *why the library is shaped this way* and describe
consequences for multiple APIs.

- [Public API boundaries](public-api-boundaries.md): crate, facade, and adapter
  responsibilities.
- [Error model](error-model.md): semantic errors, wire responses,
  classification, and redaction.

Task-oriented explanations belong in [user guides](../guides/README.md).
Enforceable public API rules belong in the
[public API design guide](../contributing/public-api-design.md). Consequential
decisions with real alternatives belong in [ADRs](../adr/README.md).
