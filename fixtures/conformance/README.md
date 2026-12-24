# Conformance Corpus

This directory contains small, machine-readable SCIM protocol cases. The
integration runner in `tests/conformance_corpus.rs` explicitly lists each case;
there is no directory walk or scripting language.

Each case has this shape:

```json
{
  "name": "projection rejects attributes and excludedAttributes in strict mode",
  "kind": "projection-strict",
  "pending": false,
  "input": {},
  "expect": {}
}
```

`pending` is optional and defaults to `false`. Pending cases are counted and
skipped by the runner; use them only for explicit future standards targets that
the current implementation is expected not to pass yet.

`kind` is a finite operation name. Current runner kinds are:

- `filter-parse`
- `filter-evaluate`
- `patch-apply`
- `patch-path-parse`
- `projection-strict`
- `schema-validate`
- `bulk-response`
- `vendor-normalize`
- `tolerant-query`

Expected failures use `expect.scimType` with the SCIM wire value, such as
`invalidFilter`, `invalidPath`, `invalidValue`, or `noTarget`. The runner still
accepts legacy `expect.errorScimType` in older fixtures. Success cases assert
concrete fields through exact expected values.

## Kind Schemas

### `filter-parse`

Parses a SCIM filter string.

```json
{
  "input": { "filter": "emails[type eq \"work\"]" },
  "expect": {
    "valid": true,
    "display": "emails[type eq \"work\"]"
  }
}
```

Valid cases require `expect.valid: true`; `expect.display` is optional and
compares the parsed filter's `to_string()` output. Invalid cases use
`expect.scimType`.

### `filter-evaluate`

Parses and evaluates a SCIM filter against a JSON resource.

```json
{
  "input": {
    "registry": "scim-v2",
    "filter": "groups.value eq \"group-123\"",
    "resource": {}
  },
  "expect": { "matches": true }
}
```

`registry` is optional; currently only `scim-v2` is special-cased.

### `patch-apply`

Applies a PATCH request to a JSON target.

```json
{
  "input": {
    "target": {},
    "patch": {}
  },
  "expect": {
    "path": "/members/0/value",
    "value": "usr_ada"
  }
}
```

Use either `patch` or `patchFixture`. Invalid cases use `expect.scimType`; add
`targetUnchanged: true` when rollback behavior is part of the baseline.

### `patch-path-parse`

Parses a PATCH path string.

```json
{
  "input": { "path": "emails[type eq \"work\"].value" },
  "expect": {
    "valid": true,
    "base": "emails",
    "filterDisplay": "type eq \"work\"",
    "subAttr": "value",
    "display": "emails[type eq \"work\"].value"
  }
}
```

Valid cases require `expect.valid: true`, `expect.base`, and `expect.display`.
`filterDisplay` and `subAttr` are optional. Invalid cases use
`expect.scimType`.

### `projection-strict`

Validates strict projection query semantics.

```json
{
  "input": {
    "attributes": "userName",
    "excludedAttributes": "emails"
  },
  "expect": { "scimType": "invalidValue" }
}
```

### `schema-validate`

Validates a generic resource with a named registry. The only registry currently
available to corpus fixtures is `scim-v2`. The runner always uses
`ValidationMode::Strict` for this kind so schema applicability, required
attributes, and unknown top-level attributes cannot silently pass through the
default lax convenience path.

```json
{
  "input": {
    "registry": "scim-v2",
    "resource": {
      "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
      "userName": "ada"
    }
  },
  "expect": { "valid": true }
}
```

Invalid cases use `expect.scimType`.

Keep one active positive/negative control pair whenever strict schema cases are
present. The current RFC 7643 controls use a valid User with `userName` and an
invalid User missing required `userName`; they prove that the strict branch is
live independently of the five pending future-red cases. Four pending cases
point to RFC 9944 sections. The fifth, empty `certificateInfo`, navigates only the
local A-28 authentication policy and must not be treated as an RFC obligation.

### `bulk-response`

Builds a bulk response from a bulk request and operation responses.

```json
{
  "input": {
    "request": {},
    "responses": []
  },
  "expect": { "scimType": "invalidValue" }
}
```

### `vendor-normalize`

Normalizes a JSON resource through a compatibility profile.

```json
{
  "input": {
    "profile": "MicrosoftEntra",
    "resource": {}
  },
  "expect": {
    "path": "/emails/0/primary",
    "value": true
  }
}
```

`customProfile` is required when `profile` is `Custom`.

### `tolerant-query`

Parses list query pairs while preserving an invalid filter as data.

```json
{
  "input": {
    "pairs": [["filter", "userName eq"]]
  },
  "expect": {
    "invalidFilter": true,
    "scimType": "invalidFilter"
  }
}
```

Fixtures must be synthetic or copied from attributed, license-compatible
sources and must not contain bearer tokens, customer identifiers, or
provider-owned secrets.
