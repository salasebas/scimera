# scim-server Protocol Audit

This audit tracks reusable protocol ideas from `scim-server` while keeping
`scim-rs` below server, provider, storage, tenancy, and async execution layers.

| scim-server area | Protocol value | `scim-rs` status | Notes |
|---|---|---:|---|
| Schema registry/discovery | Schema, ResourceType, ServiceProviderConfig metadata | COVERED | Implemented as serializable protocol models and registry-backed validation, including ResourceType-required extension enforcement |
| PATCH support | RFC-style PatchOp parsing/application | COVERED | Implemented as JSON and typed appliers with rollback, path validation, mutability checks, typed User/Group coverage, and copied `scim_v2` PATCH fixtures |
| Filter gap in server docs | Parser/evaluator/query compilation | COVERED | `scim-rs` intentionally exceeds this with parser, evaluator, neutral compiler, and mapped pushdown |
| Sorting gap in server docs | `sortBy`/`sortOrder` semantics | COVERED | Implemented as neutral `SortSpec` JSON sorting with registry-aware `caseExact`, `dateTime`, multi-valued primary handling, and registered extension paths |
| Bulk gap in server docs | Bulk request/response and planning | COVERED | Planner validates request shape, orders `bulkId:` dependencies, rejects cycles and unknown references, enforces neutral limits, and supports `failOnErrors`; execution remains caller-owned |
| Conditional operations | ETag conflict/precondition decisions | COVERED | `http` feature now evaluates `If-Match`/`If-None-Match` against current `ETag` |
| Capability introspection | ServiceProviderConfig-style capabilities | COVERED | Neutral builders and limits exist; dynamic provider introspection remains adapter/server scope |
| Schema structure validation | Duplicate/missing/mixed schema URN failures | COVERED | Strict validation rejects duplicate `schemas`, missing top-level resource schema, multiple top-level schemas, and declared extension URNs without extension objects |
| Relationship references | `$ref` fields on `Group.members` and `User.groups` | COVERED | Public User/Group serde coverage verifies SCIM `$ref` field names, and registry metadata declares reference types |
| Resource provider traits | CRUD/list/storage abstraction | OUT OF SCOPE | This crate deliberately does not own provider traits, async storage, or route mounting |
| Multi-tenancy | Tenant isolation and context propagation | OUT OF SCOPE | Belongs to adapters/servers, not the protocol engine |
| Authentication strategies | Bearer tokens/session/auth config | OUT OF SCOPE | Adapters enforce auth before invoking protocol helpers |
| MCP integration | Tool schemas and AI operation handlers | OUT OF SCOPE | This crate stays protocol-engine only and does not expose an MCP server |

Audit conclusion:

- No additional `scim-server` protocol-level feature is currently identified
  outside the implemented protocol-engine matrix.
- Provider traits, async execution, storage backends, multi-tenancy,
  authentication, route mounting, and MCP integration intentionally remain out
  of `scim-rs`.
