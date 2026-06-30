# Projection Semantics

Projection parses comma-separated `attributes` and `excludedAttributes` paths.
When `attributes` is present, `schemas` and `id` are preserved if available.
`password` is removed by default to avoid returning sensitive data.
In schema-free projection, `excludedAttributes` also cannot remove structural
`schemas` or `id`.

`Projection::from_query` is the compatibility constructor. When both
`attributes` and `excludedAttributes` are present, it first narrows to the
requested attributes and then removes excluded paths. In registry-aware
projection, `returned: always` still wins and is restored when it was present on
the source resource.

`Projection::from_query_strict` and request validation are fail-closed for SCIM
HTTP boundaries: if both parsed lists are non-empty, validation returns
`invalidValue`. Adapters should use strict validation for inbound protocol
requests and reserve compatibility projection for explicitly tolerated payloads
or internal tests.

Path projection preserves multi-valued complex shape. For example,
`attributes=emails.value,emails.type` returns `emails` as an array of objects
containing only `value` and `type`, and `excludedAttributes=emails.value`
removes `value` from each email object without dropping the array.

`Projection::apply_json_with_registry` uses `SchemaRegistry` metadata for the
SCIM `returned` characteristic. Registry-aware projection requires a resource
`schemas` array of strings registered in the supplied registry and rejects
unknown `attributes`/`excludedAttributes` paths with `invalidPath`:

- `returned: always` is restored even when `attributes` narrows the response or
  `excludedAttributes` tries to remove it.
- `returned: never` is removed even when explicitly requested.
- `returned: request` is only returned when that exact path, or one of its
  descendants, is explicitly requested. Requesting a parent complex attribute
  does not leak request-only sub-attributes.

`returned: always` is restored recursively for complex sub-attributes,
including attributes inside multi-valued extension arrays. If a caller excludes
the whole containing attribute, the returned payload is rebuilt with the
`always` sub-attributes that were present on the source resource. The same rule
applies when the containing complex attribute is `returned: request`: the
container is kept only as a wrapper for its `always` descendants unless the
caller explicitly requests more of it.

Fixture coverage includes RFC7643 User and Group payloads plus vendor payloads
with Enterprise User extensions. These tests exercise registry-aware projection
over full resources, multi-valued sub-attribute shape preservation, extension
URN paths, and exclusion precedence on realistic JSON.
