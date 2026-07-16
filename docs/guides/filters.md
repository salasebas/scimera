# Filter

> **Purpose and ownership:** the crate parses, evaluates, and neutrally compiles SCIM filters; adapters own allowlisted backend query execution.

## Scope

The filter domain parses SCIM filter expressions, evaluates them against JSON
or standard resources, and compiles them to neutral query expressions. It does
not execute a database query or decide which fields a caller is authorized to
search. Exact APIs are documented in rustdoc on
[docs.rs](https://docs.rs/scim-rs).

```rust
use scim_rs::v2::{Filter, ScimLimits};

let filter = Filter::parse_with_limits(
    r#"userName eq "ada@example.com" and active eq true"#,
    ScimLimits::default(),
)?;
let matches = filter.evaluate_json(&serde_json::json!({
    "userName": "ada@example.com",
    "active": true,
}))?;
assert!(matches);
```

## Primary entry points

- `Filter::parse` and `Filter::parse_with_limits` parse strict SCIM syntax.
- `ScimPath::parse` and `FromStr` validate attribute paths independently.
- `evaluate_json`, `evaluate_user`, and `evaluate_group` evaluate a parsed
  filter; registry variants apply schema metadata where needed.
- `compile_to_query_expr` provides a backend-neutral expression. Mapped-query
  helpers make the backend field mapping explicit.
- `MaybeFilter` and `InvalidFilter` retain invalid filter input for tolerant
  request handling; callers must explicitly convert to a strict filter.

## Boundary and limits

Filters are untrusted input. The filter depth and byte-length limits in
`ScimLimits` bound parser work. A parsed filter is syntactically valid, not an
authorization rule or an approved backend query. Map paths to storage fields
with an allowlist and apply tenant and attribute authorization outside this
crate.

`Filter::parse` follows the strict RFC 7644 grammar. Operators require the
specified whitespace, booleans and null use lowercase JSON forms, numbers are
valid JSON numbers, and strings use JSON escape and Unicode rules. `not` must
be followed by a parenthesized filter (`not (...)`). Attribute paths allow at
most one sub-attribute segment; PATCH-style suffixes after a value path belong
to `PatchPath` and are rejected here.

Registry-aware evaluation uses `SchemaRegistry` metadata for `caseExact`,
date-time comparison, nested value-path attributes, and literal/operator type
validation. It fails closed before looking up the resource value: unknown
attributes or extension URNs, unregistered resource schemas, invalid
sub-attributes, value paths on the wrong shape, and literals incompatible with
boolean, numeric, binary, reference, or date-time attributes produce
`invalidFilter`. Plain JSON evaluation remains best-effort for compatibility.

Presence checks treat `null`, empty arrays, and empty objects as absent; scalar
values, including `false`, are present. Attribute names are case-insensitive
where the protocol requires it, while schema URNs remain exact.

Strict request models reject malformed filters immediately. Tolerant wrappers
retain the raw text in `InvalidFilter` for trusted diagnostics and later
`into_strict` conversion, but public `ErrorResponse` detail is redacted and
never echoes the rejected filter.

The neutral query compiler does not generate SQL. Conservative pushdown through
`compile_mapped_filter` is limited to a single comparison and succeeds only
when the caller explicitly allowlists both the SCIM path and operator.

## Related docs

- [008 Search, list, pagination, and sorting](search-pagination-and-sorting.md)
- [013 Compatibility profiles and JSON boundaries](compatibility-profiles.md)

## Runnable quickstart

See [`examples/parse_filter.rs`](../../examples/parse_filter.rs):

```bash
cargo run --example parse_filter
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `Filter` | Strict parsed filter AST | `Filter::parse`, `parse_with_limits` |
| `MaybeFilter` | Deliberately tolerant boundary | `MaybeFilter::parse`, `into_strict` |
| `FilterEvaluator` | In-memory JSON evaluation | `FilterEvaluator::evaluate` |
| `FilterCompiler` | Neutral backend intent | compiler construction and `compile` |

## Workflow

1. Parse with explicit limits at the request boundary.
2. Optionally validate paths with a schema registry.
3. Evaluate supplied JSON or compile neutral query intent.
4. Map only allowlisted attributes and operators in the adapter.
5. Apply authorization independently of filter truth.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Invalid grammar or path | `invalidFilter`/path reason with redacted public detail |
| Excess depth, nodes, or input length | Bounded parser error (`tooMany`) |
| Invalid literal for registry type | Structured filter/schema error |
| Unsupported backend operator | Adapter mapping must reject it |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Grammar, AST, bounded parsing, JSON evaluation | SQL/LDAP/search-engine translation |
| Neutral compilation and schema-aware checks | Attribute allowlists, escaping, indexes, and query cost |
| Tolerant malformed-filter capture | Authorization and tenant scoping |

## Related reference

- [Filter API](../reference/public-api/filter.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Standards traceability](../standards-traceability.md)
