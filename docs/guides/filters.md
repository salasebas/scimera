# Filter

> **Purpose and ownership:** the crate parses, evaluates, and neutrally compiles SCIM filters; adapters own allowlisted backend query execution.

## Scope

The filter domain parses SCIM filter expressions, evaluates them against JSON
or standard resources, and compiles them to neutral query expressions. It does
not execute a database query or decide which fields a caller is authorized to
search. Exact APIs are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{Filter, ScimLimits};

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

Filters are untrusted input. Two limits in `ScimLimits` bound them:

| Limit | Default | What it counts |
|---|---:|---|
| `max_filter_depth` | 32 | Nesting. A comparison or presence test is one level. Each enclosing group, `not`, or value path adds one. |
| `max_filter_length` | 8 KiB | Bytes of filter text, and so the number of terms. |

The number of terms in an `and` or `or` chain does not count as nesting. A
lookup such as `id eq "1" or id eq "2" or ...` can grow until it reaches the
length limit. RFC 7644 sets neither limit.

`Filter` and `QueryExpr` keep a chain as one node, `And` or `Or`, whose
`LogicalOperands` holds two or more terms. A parenthesized chain stays one term
of the chain around it, so `(a pr or b pr) or c pr` has two terms, not three.
Other redundant parentheses are dropped.

A parsed filter is syntactically valid, not an authorization rule or an approved
backend query. Map paths to storage fields with an allowlist and apply tenant
and attribute authorization outside this crate.

`Filter::parse` follows the RFC 7644 grammar with some whitespace tolerance.
Comparison operators, `and`, and `or` need whitespace on both sides. `pr` needs
it only before, and `not` only after.
Booleans and null use lowercase JSON forms, numbers are valid JSON numbers, and
strings use JSON escape and Unicode rules. The parser requires whitespace
between `not` and the parenthesis: `not (...)`. The published RFC grammar has no space there (`not(...)`), but the RFC examples
do. [EID 7319](https://www.rfc-editor.org/errata/eid7319), still Reported,
proposes to add it. The parser rejects `not(...)` ([#93](https://github.com/salasebas/scimera/issues/93)). Attribute paths allow at
most one sub-attribute segment; PATCH-style suffixes after a value path belong
to `PatchPath` and are rejected here.

Registry-aware evaluation uses `SchemaRegistry` metadata for `caseExact`,
date-time comparison, nested value-path attributes, and literal/operator type
validation. Unknown attributes, invalid sub-attributes, and incompatible
literals produce `invalidFilter` when evaluation reaches them. `and` and `or`
stop early, so an error in the other operand can go unreported. An attribute
that only another resource type defines also fails, although the RFC treats it
as having no value ([#92](https://github.com/salasebas/scimera/issues/92)). An unregistered resource schema is a server
fault: HTTP 500 without a `scimType`. Plain JSON evaluation is best-effort.

Presence checks treat `null`, empty arrays, and empty objects as absent; scalar
values, including `false` and an empty string, are present. Attribute names
are case-insensitive. Schema URNs match by exact case, although the RFC makes
them case-insensitive ([#91](https://github.com/salasebas/scimera/issues/91)).

Strict request models reject malformed filters immediately. Tolerant wrappers
retain the raw text in `InvalidFilter` for trusted diagnostics and later
`into_strict` conversion, but public `ErrorResponse` detail is redacted and
never echoes the rejected filter.

`Debug` output redacts filter literals, the raw text in `InvalidFilter`, and
`ScimHttpRequest::query`. Paths, operators, and the JSON kind of each parsed
literal stay visible. `Display` for `Filter`, `ScimValue`, `PatchPath`, and
`InvalidFilter` includes the literals, so do not log it.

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
| `MaybeFilter` | Deliberately tolerant boundary | `MaybeFilter::parse`, `into_filter` |
| `QueryExpr` | Neutral backend intent | `Filter::compile_to_query_expr` |

## Workflow

1. Parse with explicit limits at the request boundary.
2. Evaluate supplied JSON, with a schema registry where metadata matters.
3. Or compile neutral query intent.
4. Map only allowlisted attributes and operators in the adapter.
5. Apply authorization independently of filter truth.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Invalid grammar or path | `invalidFilter`/path reason with redacted public detail |
| Excess depth or input length | Bounded parser error (`tooMany`) |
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
