# Filter

> **Purpose and ownership:** the crate parses and evaluates SCIM filters and exposes their syntax tree; adapters own allowlisted backend query execution.

## Scope

The filter domain parses SCIM filter expressions and evaluates them against JSON
or standard resources. Your adapter can walk the parsed tree to build a backend
query. The crate does not execute a database query or decide which fields a caller is authorized to
search. Exact APIs are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{Scim, User};

let scim = Scim::default();
let filter = scim.filter(r#"userName eq "ada@example.com" and active eq true"#)?;
let user = User::builder().user_name("ada@example.com").active(true).build();
assert!(scim.matches(&filter, &user)?);
```

## Primary entry points

- `Scim::filter` parses a filter with your limits. `str::parse::<Filter>` uses
  the default limits and suits filters written in the program.
- `Scim::matches` evaluates a filter against a `User`, a `Group`, or a JSON
  value with schema metadata.
- `schema_free::matches` evaluates JSON without schema metadata.
- `Filter` is a public tree. Match on it to translate a filter for your store.
  `Filter::compile_mapped_filter` covers the common case of one allowlisted
  comparison.
- `Scim::query_tolerant` and `Scim::search_tolerant` keep a malformed filter as
  an `InvalidFilter`, so the adapter decides what to do with it.

## Boundary and limits

Filters are untrusted input. Two limits in `ScimLimits` bound them:

| Limit | Default | What it counts |
|---|---:|---|
| `max_filter_depth` | 32 | Nesting. A comparison or presence test is one level. Each enclosing group, `not`, or value path adds one. |
| `max_filter_length` | 8 KiB | Bytes of filter text, and so the number of terms. |

The number of terms in an `and` or `or` chain does not count as nesting. A
lookup such as `id eq "1" or id eq "2" or ...` can grow until it reaches the
length limit. RFC 7644 sets neither limit.

`Filter` keeps a chain as one node, `And` or `Or`, whose
`LogicalOperands` holds two or more terms. A parenthesized chain stays one term
of the chain around it, so `(a pr or b pr) or c pr` has two terms, not three.
Other redundant parentheses are dropped.

A parsed filter is syntactically valid, not an authorization rule or an approved
backend query. Map paths to storage fields with an allowlist and apply tenant
and attribute authorization outside this crate.

The parser follows the RFC 7644 grammar with some whitespace tolerance.
Comparison operators, `and`, and `or` need whitespace on both sides. `pr` needs
it only before.
Booleans and null use lowercase JSON forms, numbers are valid JSON numbers, and
strings use JSON escape and Unicode rules. `not(...)`, as in the RFC grammar,
and `not (...)`, as in its examples, parse to the same filter. `not` always
needs the parentheses. Attribute paths allow at most one sub-attribute segment;
PATCH-style suffixes after a value path belong to `PatchPath` and are rejected
here.

The parser also rejects a value path inside another one, such as
`emails[type eq "work" and value[display eq "a"]]`. The published grammar allows
it, but [RFC 7643 §2.3.8](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.8)
forbids complex sub-attributes, so it could never match.
[EID 4690](https://www.rfc-editor.org/errata/eid4690), Held for Document Update,
calls this nesting unintentional.

Filter, sort, projection, and PATCH paths accept `$` after the first letter of a name,
as in `cost$center`, and the name `$ref`, as in `members.$ref pr`. The parser rejects
any other name that starts with `$`. The published path grammar has no `$`, but
[RFC 7643 §2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.1) allows it in
names, and the standard schemas define `$ref`.
[EID 8924](https://www.rfc-editor.org/errata/eid8924), Held for Document Update,
proposes a leading `$` for every name.

`Scim::matches` uses `SchemaRegistry` metadata for `caseExact`,
date-time comparison, nested value-path attributes, and literal/operator type
validation. Unknown attributes, invalid sub-attributes, and incompatible
literals produce `invalidFilter` when evaluation reaches them. `and` and `or`
stop early, so an error in the other operand can go unreported. An attribute
that only another resource type defines also fails, although the RFC treats it
as having no value. An unregistered resource schema is a server
fault: HTTP 500 without a `scimType`. `schema_free::matches` is best-effort.

### Bare multi-valued attributes

A comparison on a bare multi-valued complex attribute tests its `value`
sub-attribute: `emails co "example.com"` means `emails.value co "example.com"`.
This applies to every comparison operator, with the type and `caseExact` rules
of `value`. RFC 7644 §3.4.2.2 asks for a fully qualified sub-attribute, but its
own examples use the bare form. Prefer `emails.value` in filters you send.

Any other comparison on a complex attribute, such as `name co "x"` or
`addresses co "x"`, is `invalidFilter`. `emails pr` still tests the attribute
itself.

`Scim::matches` and `Query::select` use the schema. If it does not define
`value`, the filter is invalid whatever the resource stores. If it does, an
item without a `value` compares as [an unassigned value](#unassigned-values).
`schema_free::matches` sees only the stored JSON:

| Stored JSON | Result of `schema_free::matches` |
|---|---|
| Array of objects, at least one with `value` | Compares each `value` |
| Array of objects, none with `value` | `invalidFilter` |
| Single object | `invalidFilter` |
| Attribute absent or empty array | Compares one unassigned value |

Use `Scim` when a search spans many resources. Without a schema, a single
resource whose items all lack `value` fails the filter, and a comparison on an
absent complex attribute is not detected as invalid.

A parsed `Filter` keeps the bare path. An adapter that translates the tree must
treat it as the `value` sub-attribute or reject it. `compile_mapped_filter`
matches paths as written, so a mapping for `emails.value` does not cover
`emails`.

Attribute names are case-insensitive. Schema URNs match by exact case, although
the RFC makes them case-insensitive.

### Strings

Filters, sorting, and PATCH prepare both sides of a string comparison, as
[RFC 7644 §§5 and 7.8](https://www.rfc-editor.org/rfc/rfc7644.html#section-5)
require. Operators then work on the prepared text, and order is by code point.

| Attribute | What counts as equal |
|---|---|
| `userName` of a User | Case, width, and composed or decomposed accents do not count: `JOSÉ` matches `josé`, and fullwidth `ａｄａ` matches `ada` |
| Other strings with `caseExact` false | Case and composed or decomposed accents do not count. Width does |
| `password` and strings with `caseExact` true, such as `id` and `members.value` | Case counts. Composed and decomposed accents are equal |
| References and binary values | Only the same text is equal |

Accents always count, so `jose` does not match `josé`. `straße` does not match
`STRASSE`, and `é` sorts after `z`. A `userName` with a prohibited code point
never equals a valid one, and a filter that contains one is not an error. The
[decision record](../adr/string-preparation.md) gives the sources.

### Unassigned values

An absent attribute, `null`, and `[]` are the same state in
[RFC 7643 §2.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.5). A
filter compares all three as one `null`:

| Filter on an unassigned `title` | Result |
|---|---|
| `title eq null`, `title ne "x"`, `not (title pr)` | Match |
| `title ne null`, `title eq "x"`, `title pr` | No match |
| Any other operator with a value of the right type | No match |

The RFC does not say what `ne` returns here. Scimera makes it the opposite of
`eq` for a single value. Add `title pr and` to leave out unassigned values.

`pr` needs a value that is not empty. It is false for `null`, `""`, `[]`, `{}`,
and for lists and objects that hold only those. It is true for `false` and `0`.

A list matches when any item matches, also with `ne`. `emails.type ne "work"`
finds users with at least one email that is not of type `work`. Write
`not (emails.type eq "work")` to find users without a `work` email. An item that
omits `type` compares as `null`, so it matches `ne "work"`. RFC 7643 §2.4 makes
an omitted `primary` false, so an item without it matches `primary eq false` and
`primary pr`. The default does not apply when a schema gives `primary` a type
other than boolean.

A value path tests stored items only. `emails[type ne "work"]` does not match a
user without emails, but `emails.type ne "work"` does.

### Numbers and dates

Integers compare exactly over the ranges of `i64` and `u64`. Date-times compare
as instants, so the same moment in two time zones is equal. Stored values and
filters can omit the time zone. A date-time without a zone and one with a zone
have an order only when they are more than 14 hours apart, as
[XSD](https://www.w3.org/TR/xmlschema11-2/#dateTime) defines. Closer values match
no operator except `ne`. Resource validation still requires a time zone.
`schema_free::matches` compares date-times as text.

In `Scim::matches`, a comparison with a stored value of the wrong type, such as
`"yes"` in a boolean attribute, returns HTTP 500 without a `scimType`. A dotted
path such as `emails.type` skips a list item that is not an object.

### Filters in your own store

An adapter that translates a `Filter` must keep these rules. In SQL,
`title <> 'x'` skips `NULL` rows, so use `title IS DISTINCT FROM 'x'` for `ne`
and `IS NULL` for `eq null`.

SQL `lower()` does not follow [the string rules](#strings). Store
`Scim::comparison_key` of each value in its own column with a binary collation,
and query it with the key of the literal:

```rust
let scim = Scim::default();
let user_name = QueryFieldMapping::new("userName", "user_name_key")?
    .comparison_keys(&scim, CORE_USER_SCHEMA)?;
```

For `co`, `sw`, and `ew`, use functions that compare literal text, such as
`strpos` and `starts_with` in PostgreSQL or `instr` in SQLite. `LIKE` gives `%`,
`_`, and its escape character a special meaning, and in SQLite it ignores the
case of ASCII letters.

`Scim::query` and `Scim::search` reject malformed filters. `TolerantQuery` keeps
the raw text in `InvalidFilter` for trusted diagnostics, and `into_strict`
returns it as an error. The public `ErrorResponse` detail never contains the
rejected filter.

`Debug` output redacts filter literals, the raw text in `InvalidFilter`, and
`ScimHttpRequest::query`. Paths, operators, and the JSON kind of each parsed
literal stay visible. `Display` for `Filter`, `ScimValue`, and `PatchPath`
includes the literals, so do not log it. `Display` for `InvalidFilter` omits
the raw text. `InvalidFilter::raw` returns it.

The crate does not generate SQL. See
[`examples/translate_filter.rs`](../../examples/translate_filter.rs) for a
translation that fails on anything it does not support. Pushdown through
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
| `Filter` | Parsed filter tree | `Scim::filter`, `str::parse` |
| `InvalidFilter` | Malformed filter kept as data | `TolerantQuery::invalid_filter` |
| `MappedQueryFilter` | One allowlisted comparison | `Filter::compile_mapped_filter` |

## Workflow

1. Parse with `Scim::filter` at the request boundary.
2. Evaluate resources with `Scim::matches`, or translate the tree for your store.
3. Map only allowlisted attributes and operators.
4. Apply authorization independently of filter truth.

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
| Schema-aware evaluation | Attribute allowlists, escaping, indexes, and query cost |
| Tolerant malformed-filter capture | Authorization and tenant scoping |

## Related reference

- [Filter API](../reference/public-api/filter.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [RFC support](../support-matrix.md)
