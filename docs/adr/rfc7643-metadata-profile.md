# One RFC 7643 metadata profile

## Context

RFC 7643 describes standard attributes twice, in prose and in the §8.7 schema
tables. The two sometimes disagree. Validation, filters, sorting, PATCH, and
discovery all read this metadata: a wrong `caseExact` on `members.value` made
one PATCH filter remove two different members.

## Options

1. One profile that resolves each conflict from the binding text.
2. The §8.7 tables plus Verified errata. This is mechanical, but it contradicts
   §3.1 and the type rules in §2.3.
3. Selectable profiles for other readings. No adopter needs them.

## Current choice

Option 1. `SchemaRegistry::scim_v2()` is the only standard profile. Apply
Verified errata, then take the first source that decides the characteristic:

1. The common attributes in §3.1 and the `schemas` rules in §3.
2. The type rules in §2.3: references and binaries are case exact.
3. Prose about the attribute. A value defined as another resource's `id`
   compares like an `id`.
4. The §8.7 table.
5. The defaults in §§2.2 and 2.4.

Errata that are not Verified do not count as a source.

| Attribute | Choice | Reason |
|---|---|---|
| `members.value`, `groups.value`, `manager.value` | Case exact | They hold an `id`, which §3.1 makes case exact |
| `password` | Case exact | RFC 7644 §5 requires RFC 7613 preparation, which forbids case mapping |
| `Schema.name`, `ResourceType.schemaExtensions` | Optional | §§6 and 7 say OPTIONAL |
| `securityEvents.asyncRequest`, `securityEvents.eventUris` | Optional | RFC 9967 §4 does not require them |
| `securityEvents.eventUris` | Case exact | Project policy. RFC 9967 does not say, and folding would conflate identifiers |

## When to change it

Change it when an RFC, a new Verified erratum, or a real client shows a better
reading. Update the registry, the metadata fixture, and this page together.

## Consequences

- A provider with different metadata registers its own schema.
- `members.display` stays writable, although §4.2 makes every `members`
  sub-attribute immutable. Changing it needs the PATCH replace rules in
  [#99](https://github.com/salasebas/scimera/issues/99).
- Descriptions, the children of `Schema.attributes.subAttributes`, and
  `uniqueness` on complex attributes wait for
  [#112](https://github.com/salasebas/scimera/issues/112).
