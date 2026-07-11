# Filter

## Scope

The filter domain parses SCIM filter expressions, evaluates them against JSON
or standard resources, and compiles them to neutral query expressions. It does
not execute a database query or decide which fields a caller is authorized to
search. See the [exact filter reference](public-api/filter.md).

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

## Related docs

- [008 Search, list, pagination, and sorting](008-search-list-pagination-and-sorting.md)
- [013 Compatibility profiles and JSON boundaries](013-compatibility-profiles-and-json-boundaries.md)
- [Filter semantics](../filter-semantics.md)
