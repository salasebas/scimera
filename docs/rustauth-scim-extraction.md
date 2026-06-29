# RustAuth SCIM Extraction Audit

This audit tracks generic protocol behavior from `rustauth-scim` that belongs
in `scim-rs`. RustAuth-specific routes, token auth, provider rows, organizations,
storage, audit hooks, and database schema contributions stay out of this crate.

| RustAuth area | Generic protocol value | `scim-rs` status | Notes |
|---|---|---:|---|
| `resources.rs` | User, Group, Meta, member/email shapes, ETag-like version strings | COVERED | Implemented as typed SCIM resources, `Meta`, and `ETag` helpers without RustAuth mappings |
| `errors.rs` | SCIM Error envelope and `scimType`/status mapping | COVERED | Implemented as `ScimError` and `ErrorResponse`; HTTP helpers are optional |
| `filters.rs` | Parser, evaluator, value-path support, extension paths, caseExact policy, invalid-filter ingestion | COVERED | Parser/evaluator/compiler exist; registry-aware `caseExact` and `dateTime` are supported; tolerant request/query wrappers preserve malformed filters for `invalidFilter` responses. `scim-rs` is intentionally stricter than the current RustAuth parser for SCIM `not`, requiring `not (...)` |
| `filters.rs` pushdown | Safe `userName eq ...` style DB pushdown detection | COVERED | Implemented generically as `Filter::compile_mapped_filter` with caller-owned mappings |
| `patch.rs` | PATCH operation normalization, object/path handling, mutability checks | COVERED | Implemented as framework-neutral `PatchApplier`; pathless object values, dot notation, case-insensitive ops, mutability checks, typed application, rollback, primary normalization, and extension preservation are covered. Broader SCIM PATCH conformance is tracked separately from RustAuth extraction |
| `metadata.rs` | ServiceProviderConfig, ResourceType, Schema documents, ListResponse | COVERED | Implemented as neutral protocol models and fixtures |
| `metadata.rs` limits | Bulk/filter max operations/results/payload knobs | COVERED | `ScimLimits` covers parser/PATCH/Bulk/projection counts; Bulk payload-size enforcement is available through raw-slice parsing and externally measured planner input |
| `validation.rs` | Email-ish identity validation and primary email checks | COVERED | Primary uniqueness is generic and PATCH normalizes old primary siblings when setting a new primary; email identity policy is exposed opt-in via `canonical_email_identity`/`validate_email_identity` |
| `routes/common.rs` protocol helpers | Attribute projection, list/search query parsing, sorting, conditional ETag checks, response content type | COVERED | Implemented without RustAuth routing as projection, `ListQuery`, `SearchRequest`, `SortSpec`, optional `http` response helpers, and optional conditional request helpers |
| Bulk routes | `failOnErrors`, operation response shape, payload/max operations | COVERED | Planner, response limiting, operation limits, and neutral payload-size checks exist; execution/storage semantics stay with adapters |
| Routes/store/token/audit/options | Server/plugin behavior | OUT OF SCOPE | Belongs in `rustauth-scim` or another adapter crate |

Audit conclusion:

- No additional RustAuth-specific protocol extraction is currently identified
  beyond the independent SCIM conformance hardening rows for PATCH, filters,
  projection, and reference fixtures.
- Storage, provider scope, organization isolation, bearer tokens, and audit
  hooks intentionally remain outside `scim-rs`.
