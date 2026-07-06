# Filter Semantics

Filters are parsed into a public AST and can be evaluated against
`serde_json::Value`, `User`, or `Group`. The evaluator supports comparison,
presence, boolean logic, parentheses, and value-path filters over arrays.

For the public support boundary and adapter-owned search behavior, see
[Support Matrix](support-matrix.md).

`Filter::parse` is strict RFC 7644 filter parsing: comparison and logical
operators must use the required whitespace, boolean and null literals are the
lowercase JSON forms, and numbers must be valid JSON numbers. String literals
use JSON string escaping rules: invalid escapes, malformed Unicode escapes, and
unterminated strings are rejected as `invalidFilter`. Attribute paths follow
SCIM `attrPath` shape and may include at most one sub-attribute segment after
the top-level attribute.

The parser follows the SCIM `not` grammar: `not` must be followed by a
parenthesized filter, such as `not (active eq true)`. Unparenthesized forms such
as `not active eq true`, and forms without the required whitespace such as
`not(active eq true)`, are rejected as `invalidFilter`.

PATCH path suffixes belong to `PatchPath`, not normal SCIM filters.
`emails[type eq "work"].value co "@example.com"` is rejected by
`Filter::parse`; write the RFC-shaped filter as
`emails[type eq "work" and value co "@example.com"]`.

`Filter::evaluate_json_with_registry` evaluates with `SchemaRegistry` metadata.
When schema metadata is available, string comparisons honor `caseExact` and
`dateTime` attributes compare parsed RFC3339 instants instead of raw strings.
Plain `evaluate_json`, `evaluate_user`, and `evaluate_group` remain available
for callers that do not have a registry.

Registry-aware evaluation also applies metadata inside value-path filters. For
example, a custom multi-valued complex extension can mark `items.value` as
`caseExact` or `items.at` as `dateTime`, and filters such as
`items[value eq "..."]` or `items[at lt "..."]` use the nested sub-attribute
metadata while evaluating each array item.

When schema metadata is available, the evaluator rejects operators that are not
valid for the attribute type with `invalidFilter`. For example, substring
operators are only valid for string-like attributes, ordering operators are
valid for string, number, and `dateTime` attributes, and complex values must be
filtered through sub-attributes. Registry-aware evaluation also validates filter
literals before reading the resource value, so `active eq "true"`, malformed
`dateTime` strings, malformed base64/base64url literals for binary attributes,
string literals for decimal attributes, non-integer literals for integer
attributes, and non-string literals for reference attributes return
`invalidFilter` even when the target attribute is absent. Presence checks treat
`null`, empty arrays, and empty objects as not present; scalar values including
`false` are present. Plain JSON evaluation remains best-effort for compatibility
when no registry is supplied.

Registry-aware evaluation is fail-closed for schema paths: unknown top-level
attributes, unknown extension URNs, unknown value-path sub-attributes, and
value-path filters on non multi-valued complex attributes return
`invalidFilter`. The resource `schemas` member must be an array of schema URN
strings that are registered in the supplied `SchemaRegistry`. Plain JSON
evaluation continues to treat unknown paths as non-matches. Attribute names and
sub-attribute names are matched case-insensitively where RFC 7644 requires it;
schema URNs remain exact.

`Filter` serializes and deserializes as a SCIM filter string, so request models
can carry typed filters while preserving the RFC wire shape.

Strict request models reject malformed filters during deserialization or query
parsing. Server adapters that need to preserve the rest of the incoming request
can use `MaybeFilter` through `TolerantSearchRequest` or `TolerantListQuery`.
Those wrappers keep invalid filter text as `InvalidFilter`, then `into_strict`
returns an `invalidFilter` conversion error when the handler is ready to build
the SCIM error response. `InvalidFilter` keeps the raw filter text for trusted
server diagnostics, but the public SCIM `ErrorResponse` detail is redacted and
does not echo the raw filter literal.

The query compiler emits a neutral AST for all comparison operators, presence,
`and`, `or`, `not`, and value-path filters with optional projected
sub-attributes; it does not generate SQL or depend on an ORM.

For adapters that want a conservative pushdown path, `Filter::compile_mapped_filter`
maps a single comparison into a caller-owned field only when the caller has
explicitly registered that SCIM path and operator. This mirrors the useful
generic part of RustAuth SCIM's `userName eq ...` pushdown without depending on
RustAuth, SQL, storage, or a web framework.
