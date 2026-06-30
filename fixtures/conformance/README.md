# Conformance Corpus

This directory contains small, machine-readable SCIM protocol cases. The
integration runner in `tests/conformance_corpus.rs` explicitly lists each case;
there is no directory walk or scripting language.

Each case has this shape:

```json
{
  "name": "projection rejects attributes and excludedAttributes in strict mode",
  "kind": "projection-strict",
  "input": {},
  "expect": {}
}
```

`kind` is a finite operation name. Current runner kinds are:

- `filter-evaluate`
- `patch-apply`
- `projection-strict`
- `bulk-response`
- `vendor-normalize`
- `tolerant-query`

Expected failures use `expect.errorScimType` with the SCIM wire value, such as
`invalidValue` or `noTarget`. Success cases assert concrete fields through JSON
pointer paths and exact expected values. Fixtures must be synthetic or copied
from attributed, license-compatible sources and must not contain bearer tokens,
customer identifiers, or provider-owned secrets.
