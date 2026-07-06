# Feature Matrix

Status values:

- `IMPLEMENTED`: code and focused tests exist in this pass.

For public support boundaries, adapter-owned behavior, and optional feature
scope, see [Support Matrix](support-matrix.md) and
[Dependency Policy](dependency-policy.md).

| Area | Feature | Status | Tests | Docs | Notes |
|---|---|---:|---:|---:|---|
| Models | User | IMPLEMENTED | YES | YES | Core and common complex attributes |
| Models | Group | IMPLEMENTED | YES | YES | Members included |
| Models | EnterpriseUser | IMPLEMENTED | YES | YES | Typed extension attached through extension map |
| Models | Discovery resource kinds | IMPLEMENTED | YES | YES | ServiceProviderConfig plus `/ResourceTypes` and `/Schemas` ListResponse helpers; discovery resources preserve optional RFC7643 `meta` |
| Serde | User roundtrip | IMPLEMENTED | YES | YES | Preserves extension container |
| Serde | Group roundtrip | IMPLEMENTED | YES | YES | SCIM casing covered |
| Serde | Heterogeneous resource dispatch | IMPLEMENTED | YES | YES | `AnyResource` dispatches built-in resources by top-level schema URN, supports discovery fallbacks, and rejects ambiguous or missing discriminators |
| Validation | Required attrs | IMPLEMENTED | YES | YES | Strict mode enforces User/Group required attrs |
| Validation | Schemas array structure | IMPLEMENTED | YES | YES | Rejects unknowns, duplicates, missing top-level resource schema, multiple top-level schemas, and declared extensions without objects |
| Validation | Mutability | IMPLEMENTED | YES | YES | PATCH rejects read-only top-level/pathless attrs and schema immutable attrs, including filtered sub-attribute paths and typed rollback cases |
| Validation | Returned | IMPLEMENTED | YES | YES | Projection enforces registry `always`/`never`/`request` with custom, RFC, and vendor fixture coverage |
| Validation | CaseExact | IMPLEMENTED | YES | YES | Filter evaluator supports schema-aware `caseExact` plus fallback defaults |
| Validation | CanonicalValues | IMPLEMENTED | YES | YES | Strict validation checks common canonical type values, including `User.groups[].type` direct/indirect |
| Validation | Binary values | IMPLEMENTED | YES | YES | Schema validation rejects malformed base64/base64url binary values such as `x509Certificates[].value` |
| Validation | Primary uniqueness | IMPLEMENTED | YES | YES | Multi-valued primary count checked; schema-aware PATCH normalizes old sibling primary flags when setting a new primary |
| Validation | Email identity policy | IMPLEMENTED | YES | YES | Opt-in provisioning helper; not enforced by core SCIM validation |
| Validation | Operation-aware resources | IMPLEMENTED | YES | YES | `ResourceOperation` entry points reject readOnly create/replace inputs and writeOnly or `returned: never` response/PATCH-result leakage without changing structural validation |
| Filter | Lexer | IMPLEMENTED | YES | YES | Bounded input, decimal number literals, and strict JSON string literal escapes |
| Filter | Parser | IMPLEMENTED | YES | YES | Operators, groups, parenthesized `not`, value paths, schema-qualified paths, and one-level SCIM attrPath enforcement |
| Filter | Evaluator | IMPLEMENTED | YES | YES | JSON/User/Group plus registry-aware `caseExact`, `dateTime`, decimal/integer/binary/reference literal validation, presence/null semantics, operator/literal type validation, unknown-path rejection, strict registered resource `schemas`, and nested value-path metadata |
| Filter | Query compiler | IMPLEMENTED | YES | YES | Neutral AST covers all comparison operators, presence, `and`/`or`/`not`, value-path sub-attributes, and caller-owned mapped single-field pushdown |
| Patch | Request serde | IMPLEMENTED | YES | YES | Case-insensitive op names plus strict message validation helper and validated applier entry points that reject duplicate or extra message schemas |
| Patch | Path parser | IMPLEMENTED | YES | YES | Simple, subattr, filtered paths, and rejection of nested/URN-qualified value-path suffixes |
| Patch | JSON applier | IMPLEMENTED | YES | YES | Add/replace/remove, schema-aware standard registry by default, explicit schema-free mode, validated JSON entry point, core and extension pathless multi-valued append, partial extension replacement, primary normalization, schema-aware filtered extension matching, strict registered resource `schemas`, schema-aware unknown-path rejection, `scim_v2` fixtures, noTarget/invalidPath and multi-operation rollback |
| Patch | Typed applier | IMPLEMENTED | YES | YES | User/Group through JSON roundtrip with validated typed entry points, rollback on invalid typed shape, typed User extension preservation, typed core multi-valued primary normalization, typed Group immutable sub-attribute rollback, and copied `scim_v2` typed fixture coverage |
| Projection | attributes | IMPLEMENTED | YES | YES | Includes structural schemas/id, preserves multi-valued sub-attribute shape, validates registry-aware resource `schemas` and requested paths, keeps compatibility precedence with exclusions through `Projection::from_query`, restores nested `returned: always` even under `request` containers, prevents parent requests from leaking `returned: request` sub-attributes, and covers RFC/vendor payloads |
| Projection | excludedAttributes | IMPLEMENTED | YES | YES | Removes sensitive fields and multi-valued sub-attributes, validates registry-aware excluded paths, wins over requested attrs in compatibility projection except structural schemas/id and `returned: always`, and covers RFC/vendor payloads |
| Projection | strict request validation | IMPLEMENTED | YES | YES | `Projection::from_query_strict`, `SearchRequest::validate`, `TolerantSearchRequest::validate`, and ListQuery strict helpers reject non-empty `attributes` plus `excludedAttributes` with `invalidValue` |
| Search | SearchRequest | IMPLEMENTED | YES | YES | Standard fields with typed filter serde, default/exact schema URN validation, strict projection validation, index/cursor pagination DTOs, projection helpers, and tolerant invalid-filter ingestion |
| Search | ListQuery | IMPLEMENTED | YES | YES | Neutral GET query parser with index/cursor pagination DTOs, projection/sorting helpers, opt-in strict projection validation, and tolerant invalid-filter ingestion |
| Search | Sorting | IMPLEMENTED | YES | YES | `SortSpec` sorts JSON resources, honors registry `caseExact`/`dateTime`, handles primary multi-valued values and registered extension paths, and rejects unknown schema paths, unregistered resource schemas, or complex paths without sub-attributes |
| Search | ListResponse | IMPLEMENTED | YES | YES | Uppercase `Resources`, validated index page constructor, cursor response fields, optional cursor `totalResults`, exact schema validation, and page-shape validation |
| Bulk | Request/response | IMPLEMENTED | YES | YES | Standard serde shapes plus strict BulkRequest/BulkResponse validation helpers for exact message schemas, operation shape, method-specific path/data/version rules, and response status shape |
| Bulk | Planner | IMPLEMENTED | YES | YES | Validates BulkRequest shape before planning, then handles `bulkId:` ordering, unknown-reference rejection, cycle detection, payload-size checks, `failOnErrors` response limiting, and fail-closed malformed response statuses through fallible planning helpers |
| Error | ErrorResponse | IMPLEMENTED | YES | YES | Status serialized as string with exact schema/status/scimType validation helper |
| Meta | Meta | IMPLEMENTED | YES | YES | RFC3339 time support |
| Meta | ETag | IMPLEMENTED | YES | YES | Strong/weak parser, validated opaque values, weak SHA-256 helper, and Bulk/meta.version field validation |
| Schema | SchemaRegistry | IMPLEMENTED | YES | YES | User, Group, EnterpriseUser, Schema, ResourceType, ServiceProviderConfig, custom schemas/extensions, ResourceType-required extension validation, RFC7643 metadata parity coverage for high-signal attributes and discovery `meta`, specialized reference/binary/canonical/caseExact metadata, and `/Schemas` ListResponse helper |
| Schema | ServiceProviderConfig builders | IMPLEMENTED | YES | YES | Capability flags, limits, RFC 9865 pagination advertisement, RFC 9967 security events advertisement, docs URI, metadata, auth schemes |
| Events | RFC 9967 decoded DTOs | IMPLEMENTED | YES | YES | Decoded SET claim JSON, SCIM `sub_id`, URI-keyed event payloads, provisioning `data`/`attributes` validation, and async response payloads using `BulkOperationResponse`; JWT, SET delivery, streams, storage, and auth remain adapter-owned |
| Extension | Custom extension | IMPLEMENTED | YES | YES | Registry validation and flattened User extensions |
| Compat | Vendor fixture normalization | IMPLEMENTED | YES | YES | `StrictRfc`, `Custom`, `MicrosoftEntra`, `Okta`, `OneLogin`, and `GoogleWorkspace` behavior documented; JumpCloud null arrays, Entra string `primary` coercion, Entra PATCH variants, Okta User/Group/PATCH fixtures, OneLogin User/Group fixtures, no-op profiles, and negative leakage tests covered |
| HTTP | Optional helpers | IMPLEMENTED | YES | YES | Behind `http`; framework-neutral request target parsing, GET ListQuery parsing, SCIM Content-Type and Accept validation, response shape, typed/fallible status helpers, conditional ETag helpers, and RFC 9967 async request/accepted-response metadata. Adapters still own routing, auth, tenancy, body extraction, async execution, queues, storage, polling, and event delivery |
| Testkit | Conformance corpus | IMPLEMENTED | YES | YES | Feature-gated `testkit` case metadata plus an internal corpus runner cover projection strictness, schema-aware filter case behavior, Bulk fail-closed responses, vendor normalization, Okta PATCH, PATCH rollback, and tolerant invalid-filter ingestion |
| JSON Schema | Export helper | IMPLEMENTED | YES | YES | Behind `json-schema`; exports Draft 2020-12 `serde_json::Value` documents from SCIM schema metadata with `x-scim-*` annotations for mutability, returned, uniqueness, caseExact, canonicalValues, and referenceTypes |
| Features | Public flags | IMPLEMENTED | YES | YES | Active flags are `http`, `testkit`, and `json-schema`; `default = []`; compatibility is always available, and inert `compat`, `strict`, and `std` placeholders were removed |
| Docs | README | IMPLEMENTED | N/A | YES | Positioning and example |
| Docs | Comparison | IMPLEMENTED | N/A | YES | `docs/comparison.md` |
| References | `scim_v2` fixture and model parity audit | IMPLEMENTED | YES | YES | `docs/scim-v2-parity.md` records the `scim_v2` 0.4.0 audit; all JSON `test_data` fixtures are covered through vendor and PATCH-operation tests, and model/schema surface is audited through registry, serde, heterogeneous resource dispatch, tolerant filter, and compatibility tests |
| References | `rustauth-scim` generic extraction audit | IMPLEMENTED | YES | YES | Protocol-level resources, errors, filters, pushdown, PATCH, metadata, limits, search/query parsing, projection, sorting, conditional ETags, Bulk response limiting, and validation were audited; RustAuth routes, storage, tokens, provider scope, org isolation, and audit hooks are out of scope |
| References | `scim-server` protocol relevance audit | IMPLEMENTED | YES | YES | Protocol-level schema/discovery, PATCH, filters, sorting, Bulk, conditional ETags, capability data, schema validation, and relationship `$ref` handling were audited; provider traits, async storage, tenancy, auth, routing, and MCP are out of scope |
| References | standards traceability | IMPLEMENTED | YES | YES | `docs/standards-traceability.md` maps RFC 7642, RFC 7643, RFC 7644, RFC 9865, RFC 9967, and RFC 9944 support to code, tests, fixtures, adapter boundaries, and open gaps |
| License | THIRD_PARTY_NOTICES | IMPLEMENTED | N/A | YES | Reference licenses recorded |

## JSON Schema Export Design

The `json-schema` feature emits JSON Schema Draft 2020-12 documents as
dependency-free `serde_json::Value` data. It intentionally does not use
`schemars` or another schema crate in this pass. SCIM scalar and container
metadata map to JSON Schema `type`, `properties`, `items`, and `required`.
SCIM-specific behavior that JSON Schema cannot enforce with full fidelity is
kept as annotations: `x-scim-mutability`, `x-scim-returned`,
`x-scim-uniqueness`, `x-scim-caseExact`, `x-scim-canonicalValues`, and
`x-scim-referenceTypes`. SCIM registry validation remains the source of truth;
JSON Schema export is for tooling, documentation, and adapter integration.
