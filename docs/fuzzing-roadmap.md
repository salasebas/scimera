# Fuzzing Roadmap

This roadmap lists high-value fuzz targets for SCIM protocol boundary work.
It does not add fuzzing dependencies or workspace packages.

Recommended fuzz targets:

- SCIM filter parsing and display round-trips, including value paths, logical
  depth, malformed literals, and control-character handling.
- PATCH path parsing, including filtered paths, quoted brackets, nested value
  filters, suffix parsing, and schema-qualified path rejection inside value
  filters.
- ETag parsing and conditional header list handling for strong validators, weak
  validators, wildcards, optional whitespace, and malformed header bytes.
- Content-Type and Accept headers for SCIM JSON compatibility, parameter
  handling, unsupported media ranges, and control-character rejection.
- Prefer and asynchronous HTTP metadata, including `respond-async`, `wait`
  parsing, extension preferences, `Set-Txn`, and `Location` header validation.
- Projection query parsing for `attributes` and `excludedAttributes`, empty
  entries, whitespace trimming, duplicate paths, and path-count limits.
- ListQuery parsing for filters, sort fields, pagination controls, cursor
  validation, projection controls, and tolerant invalid-filter preservation.

Adding `cargo-fuzz`, AFL, libFuzzer bindings, or a separate fuzz workspace
requires maintainer approval because it changes local tooling, dependency
posture, and compile cost. A follow-up should define target ownership,
corpus storage, CI expectations, and any feature flags before adding tooling.
