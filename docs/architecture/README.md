# Public API architecture

This directory has two layers. The numbered Markdown files are maintained,
human-authored descriptions of complete SCIM public domains and workflows. The
[public-api/](public-api/README.md) directory is generated from rustdoc JSON
and is the exact symbol reference for the current all-features build.

## Authored architecture

Read the documents in order when changing public behavior:

1. [001 Naming, conventions, and facade](001-naming-conventions-and-facade.md)
2. [002 Public API map and contract](002-public-api-map-and-contract.md)
3. [003 Resource models](003-resource-models.md)
4. [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
5. [005 Filter](005-filter.md)
6. [006 Patch](006-patch.md)
7. [007 Projection](007-projection.md)
8. [008 Search, list, pagination, and sorting](008-search-list-pagination-and-sorting.md)
9. [009 Bulk](009-bulk.md)
10. [010 Errors and error responses](010-errors-and-error-responses.md)
11. [011 HTTP and ETag](011-http-and-etag.md)
12. [012 Security events](012-security-events.md)
13. [013 Compatibility profiles and JSON boundaries](013-compatibility-profiles-and-json-boundaries.md)
14. [014 Feature-gated APIs](014-feature-gated-apis.md)

The generated [facade reference](public-api/facade.md) records root exports.
Each generated domain file records definitions, fields, variants, methods,
source evidence, feature membership, and any migration override. Keep the
generated layer factual; put usage guidance and architectural decisions in the
numbered documents.

`public-api-migration-overrides.csv` remains machine input and historical
decision context. Duplicate keys are rejected by the generator. Historical rows
that no longer match the surface remain valid context and are not failures.

## Changing public API

Use this checklist for any public API change:

- Update the numbered architecture document for the affected workflow or
  contract.
- Update `public-api-migration-overrides.csv` when a symbol requires a
  migration decision or note.
- Regenerate the exact reference:

  ```bash
  cargo +nightly rustdoc -p scim-rs --lib --locked --all-features -- -Z unstable-options --output-format json
  python3 scripts/public_api_inventory.py --input target/doc/scim_rs.json --feature-set all-features --output-dir docs/architecture/public-api --overrides docs/architecture/public-api-migration-overrides.csv
  ```

- Run `python3 scripts/check_public_api_inventory.py`.
- Run the relevant feature boundary and public API tests. For changes spanning
  protocol or parser behavior, include the all-features test and documentation
  gates.
- Update examples and user-facing docs so canonical imports use
  `scim_rs::v2::{...}`.
