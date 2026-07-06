# PATCH Semantics

PATCH supports `add`, `replace`, and `remove` operations with case-insensitive
operation names. JSON application supports simple paths, sub-attributes,
extension paths, and filtered multi-valued paths such as
`emails[type eq "work"].value`.

For the public support boundary and adapter-owned persistence behavior, see
[Support Matrix](support-matrix.md).

`PatchPath` is a parsed protocol type and serializes/deserializes as the SCIM
path string used in each PATCH operation. Parsed paths follow SCIM `attrPath`
shape: a path can target a top-level attribute or one sub-attribute, and the
suffix after a filtered value-path such as `emails[type eq "work"].value` must
be a single sub-attribute rather than another nested path or schema-qualified
URN. Filtered PATCH path parsing is quote-aware, so `]` inside a JSON string
literal does not end the value filter. The bracket contents use the restricted
SCIM `valFilter` grammar: relative item sub-attribute comparisons, presence,
`and`, `or`, `not (...)`, and parentheses are allowed, while nested value paths
and schema-qualified paths inside the brackets are rejected.

`PatchRequest::validate` and `validate_with_limits` provide strict,
framework-neutral message checks for handlers that want to enforce the PatchOp
message schema exactly once, non-empty `Operations`, operation count limits,
required operation values, and required remove paths before applying a patch.
Strict validation requires the request body to include the PatchOp schema URN
explicitly; omitted `schemas` is not accepted by `validate`.
`PatchApplier::new()` creates a schema-aware applier backed by the standard
SCIM v2 registry. Use `schema_registry` when custom extension schemas are
needed, or `PatchApplier::schema_free()` when callers intentionally accept
partial/vendor JSON resources and enforce equivalent schema controls elsewhere.
`PatchApplier::apply_validated_json`, `apply_validated_to_user`, and
`apply_validated_to_group` run those message checks before applying the patch
and are the recommended entry points for inbound SCIM PATCH handlers. The
direct applier methods remain tolerant of omitted `schemas` when callers
intentionally accept vendor payloads and call the applier directly.

In schema-aware mode, the applier checks schema mutability, rejects resource
`schemas` entries that are not registered, rejects PATCH paths and pathless
object attributes that are not registered for the target resource schemas,
validates filtered PATCH sub-attributes against the multi-valued complex
attribute schema, evaluates filtered PATCH matches with relative schema
metadata, coerces single `add` values for absent multi-valued attributes into
arrays, appends pathless `add` values to existing multi-valued attributes,
applies pathless `add` and `replace` to registered extension attributes without
replacing the whole extension container, normalizes existing sibling `primary`
flags when an incoming multi-valued value is marked `primary: true`, and
adds registered extension schema URNs to `schemas` when a qualified extension
path or pathless extension object writes extension data, and validates the
patched resource before committing the mutation. If validation or any operation
fails, the input JSON is left unchanged; multi-operation PATCH requests are
committed atomically through `PatchApplier` and the public JSON applier.

The applier rejects mutation of read-only protocol attributes such as `id`,
`meta`, `schemas`, and `groups`, including operations that omit `path` and merge
an object into the target resource. Schema-free mode applies the same structural
protection after normalizing schema-qualified core paths, so paths such as
`urn:ietf:params:scim:schemas:core:2.0:User:id` are also protected.

Typed `User` and `Group` application round-trips through JSON and assigns the
typed value only after JSON application and typed deserialization both succeed.
This gives typed callers the same rollback behavior as JSON callers when a
patch produces an invalid resource shape.

Current coverage includes RFC-style PATCH operations for:

- pathless `add` and `replace` object merges
- whole-attribute `add`, `replace`, and `remove`
- pathless `add` append behavior for existing multi-valued attributes
- pathless `add` append and single-value wrapping for registered extension
  multi-valued attributes
- pathless `replace` for registered extension attributes without dropping
  sibling extension attributes
- registered extension writes that add the extension URN to `schemas`
- filtered multi-valued removal
- filtered complex-value replacement
- filtered sub-attribute replacement
- schema-aware filtered extension replacement/removal with `caseExact`
- typed `User`/`Group` rollback on invalid patched shapes
- typed `User` extension preservation through schema-aware PATCH
- typed `User` pathless multi-valued append with primary normalization
- typed `Group` rollback for schema-aware immutable member sub-attributes
- typed `User`/`Group` application for copied `scim_v2` PATCH fixtures
- multi-operation remove-then-add sequences
- schema-aware primary normalization for multi-valued complex attributes
- atomic rollback when a later operation fails after earlier operations mutated
  the working resource

The integration suite also applies all ten copied `scim_v2`
`operations_01.json` through `operations_10.json` PATCH fixtures against
explicit JSON resources. Those fixtures cover group member adds/removes,
compound filtered removal, whole-attribute replacement, filtered complex
replacement, filtered sub-attribute replacement, and pathless object merges.
The same fixture set is also exercised through typed `User` and `Group`
application for the operations that target those resource kinds.

Negative coverage verifies that missing targets return `noTarget`, malformed
filtered targets return `invalidPath`, immutable schema sub-attributes return
`mutability`, filtered paths enforce sub-attribute mutability such as
`members[value eq "..."].value`, schema-aware unknown PATCH paths return
`invalidPath`, unknown resource schema entries return `invalidValue`, unknown
filtered sub-attributes return `invalidPath`, unknown filter attributes return
`invalidFilter`, and the target resource is left unchanged on failure.

The PATCH conformance matrix is tracked in `docs/feature-matrix.md`.
