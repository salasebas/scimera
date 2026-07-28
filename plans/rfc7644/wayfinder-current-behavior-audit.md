# RFC 7644 current-behavior and ownership audit

Implementation audit for [issue 52, Audit current RFC 7644 behavior against the
reviewed baseline](https://github.com/salasebas/scimera/issues/52), under the
context-only [issue 48 map](https://github.com/salasebas/scimera/issues/48).

## Provenance and scope

- Cut-off: **2026-07-27**.
- Audited implementation revision:
  [`f73d9219a1d819712babc9675f092f1ffc6c657b`](https://github.com/salasebas/scimera/commit/f73d9219a1d819712babc9675f092f1ffc6c657b),
  the exact `origin/main` selected by the required pre-push base refresh.
- Reviewed baseline inputs: the durable
  [issue 50 resolution](https://github.com/salasebas/scimera/issues/50) and the
  [normative baseline at exact commit `bc1d61bbe41abf6e4afc323f47938250e6f84cae`](https://github.com/salasebas/scimera/blob/bc1d61bbe41abf6e4afc323f47938250e6f84cae/plans/rfc7644/wayfinder-normative-baseline.md).
  The source implementation, tests, fixtures, and Cargo manifests at that
  baseline commit are byte-identical to the audited revision. Between the
  original audit branch point `b1042bb80b5837aec1c4997cb694919949e366d9` and
  this revision, main changed only five GitHub workflow files and `Cargo.lock`;
  the refreshed dependency resolution is covered by the full committed-head
  gate. The baseline and issue resolution are reviewed research inputs, not
  the implementation revision, normative authority, or canonical trace-card
  inventory.
- Normative authority: the published
  [RFC 7644](https://www.rfc-editor.org/rfc/rfc7644.html), its
  [current RFC Editor metadata](https://www.rfc-editor.org/info/rfc7644), the
  [complete errata catalog](https://www.rfc-editor.org/errata/rfc7644) with the
  reviewed local treatment, its seventeen incorporated normative references,
  and the directly updating [RFC 9865](https://www.rfc-editor.org/info/rfc9865)
  and [RFC 9967](https://www.rfc-editor.org/info/rfc9967) only where they update
  RFC 7644 behavior.
- Current RFC Editor state was refreshed at the cut-off: RFC 7644 is updated by
  RFCs 9865 and 9967 and has 18 errata: Verified EIDs 6893, 7898, 7916, 8096,
  and 8365; Reported EIDs 4978, 5050, 5295, 6010, 7319, 7322, and 8057; Held for
  Document Update EIDs 4670, 4690, 7122, 8084, 8097, and 8367. Status, not age
  or local convenience, controls the Base profile.
- Local policy: [standards conformance](../../docs/standards-conformance.md),
  [traceability instructions](../../docs/rfcs/README.md), and the
  [trace-card template](../../docs/rfcs/TEMPLATE.md).

The audit re-read the complete 294-candidate baseline against current request
and response types, raw and decoded query handling, URI/path parsing, filter
parsing and evaluation, sorting, pagination, projection, POST search,
HTTP-neutral helpers, conditional requests, CREATE/PUT/DELETE boundaries,
PATCH, Bulk, error responses, discovery bindings, security handoffs, tests,
fixtures, feature combinations, the compatibility facade, and active
traceability evidence. A type, parser, serde round trip, fixture, planner, or
in-memory helper is credited only for that bounded result; it is not endpoint
or end-to-end service evidence.

This is an audit/evidence slice. It changes no SCIM runtime behavior and does
not claim normative-inventory completion, conformance certification, a
coverage percentage, or independent review. Exact final commit and PR head
synchronization necessarily remain external delivery evidence because a
commit cannot attest its own SHA.

## Method and classification

Every matrix row below names the exact candidate range it reconciles. The
baseline remains authoritative for each candidate's exact requirement level,
actor, applicability condition, direction, enforcement point, required
outcome, incorporated reference, and reviewed errata treatment. Grouping only
co-locates candidates with one current implementation boundary; it does not
merge or weaken their semantics. Taken together, the rows cover all 294
candidates exactly once.

| Term | Meaning in this report |
|---|---|
| `implemented` | The bounded required outcome exists and has current code/test evidence. Adjacent service duties are excluded. |
| `partial` | Useful representation or processing exists, but an independently necessary context, outcome, or handoff is absent. |
| `misimplemented` | HEAD accepts, rejects, emits, or advertises behavior contrary to the reviewed Base profile. |
| `missing` | No executable implementation or sufficiently typed terminal handoff was found. |
| `external` | The duty terminates in an adapter or deployment; it remains applicable and needs executable or operational evidence. |
| Owner `crate` | Deterministic representation, parsing, validation, normalization, comparison, or outcome construction belongs locally. |
| Owner `shared` | The crate owns a deterministic contract while a caller supplies persistence, policy, authorization, or routing context. |
| Owner `adapter` | Route binding, persistence, atomic state transitions, headers, identity, authorization, and runtime capability truth. |
| Owner `deployment` | TLS, key/credential custody, isolation, operational privacy, rate controls, and protected infrastructure. |

Producer requirements do not automatically authorize consumer rejection.
External ownership does not make mandatory behavior not applicable, and prose
documentation is not executable proof of a handoff.

## Exact candidate reconciliation

In `Actor / applicability / direction`, semicolon-separated clauses preserve
the materially different actors or activation conditions within a range. The
required outcome is deliberately concrete; the baseline supplies finer
per-candidate wording and requirement levels.

| Audit ID / exact baseline candidates | Actor / applicability / direction; required outcome | Terminal owner / enforcement | Current decision and exact evidence | Gap classification / precise follow-up ownership |
|---|---|---|---|---|
| <a id="a-01"></a>`A-01` `1.2-01`, `1.3-01`–`1.3-03` | Implementer/configuration/client; whenever forming or configuring a Base URI; outbound/local. Percent-encode URL components, forbid a Base URI query, and support appended path/query and optional version segments. | `shared`; URI type + adapter configuration/serialization | `ScimHttpRequest` accepts a separated raw path/query and leaves resource-ID percent decoding adapter-owned at [`request.rs:64-75`](../../src/v2/http/request.rs#L64), but no Base URI type or serializer exists. | `missing` typed Base URI/encoding contract. **#57** owns URI types; the RFC 7644 HTTP/route workstream scheduled by **#48** owns composition and version-root handoff. |
| <a id="a-02"></a>`A-02` `2-01`–`2-10`, `2.1-01`–`2.1-04`, `2.2-01` | Provider, client, token issuer, adapter, deployment; whenever the selected authentication/token/anonymous profile activates; inbound, outbound challenge, and operational. Validate credentials, map subject and policy, authorize each action, emit required challenges, and apply threat controls. | `adapter` + `deployment`; authenticated route middleware, authorization decision, challenge builder, TLS/token operations | The public engine exports no authentication/authorization SPI or challenge headers ([`v2/mod.rs:24-75`](../../src/v2/mod.rs#L24)); the minimal response holds only status/content type/body ([`response.rs:8-17`](../../src/v2/http/response.rs#L8)). Documentation assigns the boundary but cannot prove it. | `external` with a `missing` executable handoff. The **#48 security/adapter workstream** must define subject, grant/scope, authorization, anonymous-policy, and `WWW-Authenticate` inputs/outcomes; deployment owns token/TLS controls. |
| <a id="a-03"></a>`A-03` `3.1-01`–`3.1-06` | Resource/message producer and provider; every SCIM resource/message/request/response; bidirectional. Use the right schema namespace, keep message schemas out of discovery, process operation semantics, and return interpreted state. | `crate` + `shared`; decode/validation + operation outcome | Message constants and DTO validators exist ([`v2/mod.rs:29-42`](../../src/v2/mod.rs#L29)), but raw serde helpers frequently decode without validation and no common request-to-interpreted-state executor exists. | `partial`. **#55** owns raw/decoded/validated states; **#58** owns registry/discovery exclusion; **#60** plus the RFC 7644 lifecycle workstream own interpreted state and response composition. |
| <a id="a-04"></a>`A-04` `3.2-01`–`3.2-08` | Client/provider/adapter; standard and extended routes for every method; request and response. Bind the method/endpoint tables, prohibit PUT-create, apply HTTP method semantics, return JSON bodies and aligned HTTP/SCIM errors. | `shared` + `adapter`; target dispatcher + typed operation outcome + route | Target classification recognizes standard/custom names, search, Bulk, and discovery at [`request.rs:291-325`](../../src/v2/http/request.rs#L291), but does not validate method-target legality, Base-root query, version roots, bodies, PUT nonexistence, or route execution. | `partial`. New **#48 HTTP dispatcher/outcome workstream** owns method-target legality and typed terminal outcomes; adapters mount routes and establish existence. |
| <a id="a-05"></a>`A-05` `3.3-01`–`3.3-12`, `3.3.1-01` | Client/provider; CREATE and creation endpoint selection; inbound/outbound when creating. Accept the representation, ignore provider-controlled input, assign ID/meta/location/version, persist, return 201 plus body and Location, and apply projection. | `shared` + `adapter`; lifecycle normalization, persistence transaction, response outcome | Operation validation models Create but rejects readOnly input rather than ignoring it at [`validation.rs:467-474`](../../src/v2/schema/validation.rs#L467), locked by [`validation.rs:780`](../../tests/validation.rs#L780). No create executor or response headers exist. | `misimplemented` readOnly treatment and `missing` lifecycle. **#60** owns normalization; the new **#48 lifecycle/outcome workstream** owns CREATE semantics; adapter owns ID, persistence, uniqueness, and absolute Location. |
| <a id="a-06"></a>`A-06` `3.4-01`–`3.4-02`, `3.4.1-01`–`3.4.1-02` | Client/provider; resource retrieval by identifier or query; inbound/outbound. GET the target, return 200 existing state, and apply default/always returned semantics. | `shared` + `adapter`; route lookup + projection + response outcome | Resource targets are classified with a raw ID ([`request.rs:64-75`](../../src/v2/http/request.rs#L64)); schema-aware projection prunes by returned metadata ([`projection/apply.rs:30-54`](../../src/v2/projection/apply.rs#L30)). They are not composed with lookup, authorization, status, or headers. | `partial`. **#60** owns response projection; **#57** owns decoded ID/URI identity; HTTP/lifecycle workstream owns GET outcome; adapter owns lookup/authz. |
| <a id="a-07"></a>`A-07` `3.4.2-01`–`3.4.2-09` | Client/provider; resource, collection, or Base-root query; inbound/outbound. Ignore unknown parameters, emit exact ListResponse cardinalities, and return a 200/zero-result response. | `crate` + `shared`; query parse, dataset execution, response validation/serialization | `ListQuery` ignores unknown keys, while `ListResponse` makes `totalResults`, `startIndex`, and `itemsPerPage` optional and always serializes `Resources` ([`list_response.rs:12-29`](../../src/v2/search/list_response.rs#L12)); validation treats missing total as cursor-shaped even without cursor fields ([`list_response.rs:71-102`](../../src/v2/search/list_response.rs#L71), [`list_response.rs:147-149`](../../src/v2/search/list_response.rs#L147)). | `misimplemented` base shape; `missing` root/dataset outcome. New **#48 query executor/ListResponse workstream** owns distinct base/cursor shapes and zero-result/tooMany outcomes; adapter supplies authorized dataset and totals. |
| <a id="a-08"></a>`A-08` `3.4.2.1-01`–`3.4.2.1-05` | Provider/evaluator/client; Base-root or multi-resource query; inbound/local/outbound. Query every authorized resource type, support `meta.resourceType`, apply filters, map oversized work to `tooMany`, and treat undefined attributes as no value. | `shared`; registry-backed dataset query + evaluator + error outcome | The evaluator returns false for undefined registry attributes, but there is no Base-root target/executor or heterogeneous authorized dataset. `ScimError` can represent `tooMany`, not decide it. | `partial` bounded evaluator, otherwise `missing`. **#58** owns registry/resource-type identity; new **#48 query executor workstream** owns root scope, limits, and outcome; adapter supplies datasets/authz. |
| <a id="a-09"></a>`A-09` `3.4.2.2-01`–`3.4.2.2-07`, `3.4.2.2-12`–`3.4.2.2-13`, `3.4.2.2-15`–`3.4.2.2-18`, `3.4.2.2-20`, `3.4.2.2-22`–`3.4.2.2-23`, `3.4.2.2-25` | Client/provider/parser; filtering enabled and filter/operator/valuePath syntax used; wire/parse/configuration. Parse the published grammar, case-insensitive names/operators, optional extensions, grouping, and the published precedence; reject unsupported operators as invalidFilter. | `crate` + `shared`; filter parser/profile + capability truth | Recursive descent implements conventional `not`/`and`/`or` precedence ([`parser.rs:94-159`](../../src/v2/filter/parser.rs#L94)), not the literal published order; nested value paths are rejected ([`parser.rs:258-264`](../../src/v2/filter/parser.rs#L258)). These silently adopt Held EIDs 4670/4690 without a named non-default profile. | `misimplemented` Base profile plus `partial` extension contract. **#56** owns AttributeName identity; new **#48 filter-profile workstream** must implement the published Base behavior or expose narrowly named opt-in held-errata profiles and capability wiring. |
| <a id="a-10"></a>`A-10` `3.4.2.2-08`–`3.4.2.2-11`, `3.4.2.2-14`, `3.4.2.2-19`, `3.4.2.2-21`, `3.4.2.2-24` | Provider/evaluator; valid filter applied to candidate state; local/outbound. Apply schema-type, multivalue same-element, default-effective-state, operator, presence, ordering, and caseExact semantics. | `crate` + `shared`; registry validation/evaluator + lifecycle effective state | Registry-backed evaluation validates types and same-element value paths, but numbers flow through `f64`, strings use ASCII-oriented folding, empty strings count as present, and no effective defaulted state is supplied ([`evaluate.rs:540`](../../src/v2/filter/evaluate.rs#L540), [`evaluate.rs:698-725`](../../src/v2/filter/evaluate.rs#L698)). | `partial`/`misimplemented`. **#59** owns scalar/null/numeric/string semantics; **#60** owns effective state; filter workstream composes full prevalidation and dataset outcomes. |
| <a id="a-11"></a>`A-11` `3.4.2.3-01`–`3.4.2.3-05` | Provider/sorter; sort capability enabled and `sortBy` used; inbound/local/outbound. Sort by schema type, primary-or-first multivalue, missing-value order, ascending default, and caseExact Unicode order. | `crate` + `shared`; sort primitive + dataset executor/capability | Sorting implements primary-or-first and missing-value placement, but numeric comparison uses `f64` and case-insensitive strings use lowercase rather than the incorporated Unicode/PRECIS behavior. No query executor consumes it. | `partial`. **#59** owns comparison; new **#48 query executor workstream** composes sort and truthful capability; adapter owns stable result source. |
| <a id="a-12"></a>`A-12` `3.4.2.4-01`–`3.4.2.4-07` | Client/provider; index pagination requested; inbound/local/outbound. Normalize negative start/count, cap returned items, preserve totals, and encode correct page metadata. | `crate` + `shared`; pagination intent + dataset page outcome | `Pagination` normalizes start/count, but parsing rejects a requested count above a configured maximum ([`pagination.rs:31-63`](../../src/v2/search/pagination.rs#L31)), even though base semantics allow the provider to return fewer; the response shape is not Base/cursor-separated. | `misimplemented` request interpretation and `partial` result composition. Query/ListResponse workstream owns; adapter supplies totals/window. |
| <a id="a-13"></a>`A-13` `3.4.2.5-01`–`3.4.2.5-04` | Client/provider; retrieval/search with selectors; inbound/local/outbound. Support both selectors, validate notation, preserve returned=always, and apply metadata-driven inclusion/exclusion. | `crate` + `shared`; projection parse/apply + response composition | Strict construction rejects both selectors, while compatibility construction silently prefers `attributes`; `ListQuery::projection` uses compatibility and exposes strict validation separately ([`query.rs:202-220`](../../src/v2/search/query.rs#L202)). Registry projection correctly restores `returned=always` and includes `returned=request` only when requested ([`projection/apply.rs:404-426`](../../src/v2/projection/apply.rs#L404)). | `partial`, with an unsafe default composition choice. **#60** owns lifecycle projection and the new query/HTTP workstream must choose the reviewed mutually-exclusive Base policy explicitly. |
| <a id="a-14"></a>`A-14` `3.4.3-01`–`3.4.3-08` | Client/provider/adapter; POST to root/resource `/.search`; inbound/outbound. Require exact SearchRequest schema, apply normal query semantics, and return ListResponse. | `crate` + `shared` + `adapter`; target/body validation + query executor | Search targets and DTO exist, but `SearchRequest.schemas` defaults to the expected schema so an omitted required member is synthesized ([`request.rs:19-26`](../../src/v2/search/request.rs#L19)); no target-body dispatcher/executor exists. | `misimplemented` required schema presence and `missing` execution. **#55** owns raw-vs-validated state; HTTP/query workstreams own dispatch and outcomes. |
| <a id="a-15"></a>`A-15` `3.5-01`–`3.5-02`, `3.5.1-01`–`3.5.1-13` | Client/provider; PUT always and optional PATCH capability; inbound/local/outbound. Never create on PUT, apply omission policy, replace mutable state, compare immutable prior values, ignore readOnly input, persist, and return exact response state/status/headers. | `shared` + `adapter`; lifecycle normalization + prior-state transaction + outcome | Replace validation exists but has no prior-state input, rejects readOnly instead of ignoring it, and cannot implement omission policy, existence, persistence, version, Location, or returned state ([`validation.rs:454-490`](../../src/v2/schema/validation.rs#L454)). | `misimplemented` validation and `missing` PUT executor. **#60** owns normalization/prior-state contract; lifecycle workstream owns typed outcomes; adapter owns transaction/existence/version. |
| <a id="a-16"></a>`A-16` `3.5.2-01`–`3.5.2-21` | Client/provider/parser; PATCH capability selected and PatchOp received; inbound/local/outbound. Validate exact message shape and operations, apply the sequence atomically, enforce mutability/path semantics, and return final state or one correct error. | `crate` + `shared` + `adapter`; parse/validation + in-memory apply + persisted transaction | Exact schema/nonempty operation validation and a clone-then-commit in-memory applier exist ([`patch/request.rs:58-91`](../../src/v2/patch/request.rs#L58), [`patch/json_applier.rs:36-57`](../../src/v2/patch/json_applier.rs#L36)). Public direct serde and unvalidated apply remain possible; persistence atomicity and operation outcome are absent. Unknown operations are rejected as input, though producer wording alone does not settle extension-consumer policy. | `partial`. **#55/#56/#59/#60** supply validated identity/value/lifecycle primitives; new **#48 PATCH workstream** owns complete semantics and named extension policy; adapter owns persisted atomicity/authz/version. |
| <a id="a-17"></a>`A-17` `3.5.2.1-01`–`3.5.2.1-09` | Provider PATCH applier; each `add`; local. Add pathless/path values, append multivalues without duplicate effects, set complex subattributes without discarding peers, and handle filtered no-match under reviewed policy. | `crate`; schema-aware mutation | Add supports path/pathless values, but array append does not establish duplicate no-op semantics or generated timestamp behavior. Filtered no-match returns `noTarget`, matching the reviewed strict Base decision while EID 8097 remains Held, but the policy is not named. | `partial`. PATCH workstream owns value identity/dedup, timestamp context, and explicit held-errata opt-in if offered. |
| <a id="a-18"></a>`A-18` `3.5.2.2-01`–`3.5.2.2-06` | Provider PATCH applier; each `remove`; local/outbound error. Require a path, remove selected values/attributes, map no match to noTarget, and enforce required/mutability post-state. | `crate`; path resolution + mutation + final validation | Remove requires a path and reports target absence, but fragmented path identity and final schema error mapping can yield invalidValue rather than the required operation-specific result. | `partial`. **#56/#60** own identity/final validation; PATCH workstream owns exact error selection and operation context. |
| <a id="a-19"></a>`A-19` `3.5.2.3-01`–`3.5.2.3-07` | Provider PATCH applier; each `replace`; local. Replace selected values, preserve unspecified writable complex subattributes where required, and map absent targets consistently. | `crate`; schema-aware mutation | Replace can insert/replace paths, but replacing a complex path can replace the object wholesale and lose unspecified writable subattributes. Immutable multivalue descendants are compared by array index ([`mutability.rs:170-230`](../../src/v2/patch/json_applier/mutability.rs#L170)), rejecting legitimate membership replacement. | `misimplemented`. **#56/#59/#60** plus PATCH workstream own merge, value identity, and immutable comparison. |
| <a id="a-20"></a>`A-20` `3.6-01`–`3.6-06` | Client/provider; DELETE existing/missing resource; inbound/outbound. Delete atomically, return 204 without body, then 404 for future access, with conditional/version handling. | `shared` + `adapter`; delete outcome + persistence | DELETE is only a method enum and target classification; the response type requires a body value and has no empty-body/header outcome ([`response.rs:8-17`](../../src/v2/http/response.rs#L8)). | `missing`. HTTP/lifecycle workstream owns typed delete/not-found/empty outcomes; adapter owns existence, atomic deletion, authorization, and persistence. |
| <a id="a-21"></a>`A-21` `3.7-01`–`3.7-20`, `3.7.1-01`–`3.7.1-02`, `3.7.2-01`–`3.7.2-03` | Client/provider/Bulk processor; Bulk capability selected and request received; inbound/local/outbound. Validate limits and operations, resolve only valid bulkId references, honor failOnErrors, execute normal operations, and return per-operation results. | `shared` + `adapter`; raw-body validation + planner/executor + persistence | DTO validation enforces exact schema, operation count, unique IDs, and raw byte limits only through byte/string constructors. Paths use a hard-coded allowlist that accepts discovery mutation and rejects registered custom types ([`bulk/request.rs:201-241`](../../src/v2/bulk/request.rs#L201)). Planner scans arbitrary strings for `bulkId:` references and does not rewrite values. | `misimplemented` path/reference semantics and `missing` executor. **#57/#58** own references/registry; new **#48 Bulk executor workstream** owns raw-body contract, dispatch/substitution and per-op outcomes; adapter executes/persists. |
| <a id="a-22"></a>`A-22` `3.7.3-01`–`3.7.3-04`, `3.7.4-01`–`3.7.4-04` | Bulk processor; dependency, circular reference, and failure-limit conditions; local/outbound. Order resolvable dependencies, attempt circular sets as specified, stop only after the configured failure threshold, and mark unprocessed operations correctly. | `shared`; planner + executor policy | Planner detects dependencies but returns `DependencyCycle` before attempting the set; it normalizes `failOnErrors` with `.max(1)`, silently changing zero ([`bulk/planner.rs:128-145`](../../src/v2/bulk/planner.rs#L128), [`bulk/planner.rs:391-396`](../../src/v2/bulk/planner.rs#L391)). | `misimplemented`. Bulk workstream owns explicit zero policy, cycle execution behavior, failure accounting, and unprocessed results. |
| <a id="a-23"></a>`A-23` `3.8-01`–`3.8-09` | Client/provider; every body/media negotiation; inbound/outbound. Use UTF-8 JSON, default missing format to `application/scim+json`, accept/emit negotiated SCIM JSON, and reject unsupported formats correctly. | `shared` + `adapter`; header parsing + response construction | Accept parsing handles SCIM JSON, `application/json`, wildcards and q-values, but body methods reject absent Content-Type ([`request.rs:142-190`](../../src/v2/http/request.rs#L142)), contrary to the default-format rule. Response always has one static content type. | `misimplemented` default and `partial` negotiation. New HTTP workstream owns typed media decision/response; adapter owns actual header extraction/emission. |
| <a id="a-24"></a>`A-24` `3.9-01`–`3.9-06`, `3.14-01`–`3.14-05` | Client/provider; versioned resource and conditional request; inbound/outbound/local. Bind `meta.version` and ETag, emit headers, apply strong/weak preconditions atomically, and return 304/412 correctly. | `shared` + `adapter`; ETag parser/decision + atomic state transaction + headers | ETag parsing and conditional decisions exist ([`conditional.rs:33-67`](../../src/v2/http/conditional.rs#L33)); tag parsing permits wildcard mixed with entity tags, and no transaction or response ETag header connects decisions to state. | `partial`/`misimplemented`. HTTP/lifecycle workstream owns legal header grammar and typed outcomes; adapter owns atomic read-check-write and version source. |
| <a id="a-25"></a>`A-25` `3.10-01`–`3.10-04` | Client/provider/parser/evaluator; every attribute path in query, filter, sort, projection, PATCH, and discovery; wire/local. Treat schema URI, attribute, and subattribute facets case-insensitively and resolve one schema-aware identity. | `crate`; shared AttributeName/path resolver | `ScimPath` folds attribute components but compares schema prefixes exactly ([`filter/path.rs:89-115`](../../src/v2/filter/path.rs#L89)); JSON access and registries use other identity rules. | `misimplemented`. **#56** owns AttributeName identity; **#57** owns URI identity; every consumer workstream must use their shared resolver. |
| <a id="a-26"></a>`A-26` `3.11-01`–`3.11-06` | Provider/adapter; `/Me` capability selected or unsupported; inbound/outbound. Resolve authenticated subject directly or by 308, emit permanent Location when direct, and return **501** when unsupported. | `shared` + `adapter`; capability/subject resolution + response outcome | `/Me` is only classified as an endpoint ([`request.rs:44-59`](../../src/v2/http/request.rs#L44)); there is no subject input, capability, 308/direct outcome, Location, or 501 unsupported outcome. | `missing`. New **#48 `/Me`/HTTP outcome workstream** owns typed capability/result; adapter owns authenticated subject and route. |
| <a id="a-27"></a>`A-27` `3.12-01`–`3.12-11` | Provider/error mapper; every failed operation; outbound. Emit exact Error schema/status string/scimType/detail, keep HTTP and body status aligned, and include authentication challenge when applicable. | `crate` + `shared` + `adapter`; error DTO + operation mapper + HTTP headers | `ErrorResponse` validates exact schema/status/scimType relationships and `ScimError` centralizes public detail; no universal operation-outcome mapping binds body status to HTTP, Bulk nested errors, or challenge headers. | `partial`. New **#48 error/outcome workstream** owns exhaustive operation mapping; Bulk workstream owns nested error shape; adapter emits HTTP/auth headers. |
| <a id="a-28"></a>`A-28` `3.13-01`–`3.13-04` | Provider/client; optional versioned endpoint roots; inbound/outbound. Support coexisting versions only intentionally and return 404 for unsupported versions. | `shared` + `adapter`; Base URI/version route contract | `/v2/Users` is parsed as resource `Custom("v2")` with ID `Users`, not a version root; no version capability or unsupported-version outcome exists. | `missing`. **#57** plus HTTP dispatcher workstream own version-root type/decision; adapter mounts supported roots. |
| <a id="a-29"></a>`A-29` `4-01`–`4-09` | Provider; discovery endpoints requested or capability emitted; outbound/local. Return exact discovery resources and make advertised authentication, PATCH, Bulk, filter, sort, ETag, cursor, and async facts truthful. | `shared` + `adapter`; registry/capability projection + route outcome | Discovery DTO/builders exist, but `ServiceProviderConfig::default` advertises PATCH, Bulk, filter, sort, and ETag without executable facts ([`service_provider_config.rs:528-545`](../../src/v2/schema/service_provider_config.rs#L528)). RFC 9967 metadata incorrectly marks independently optional `asyncRequest`/`eventUris` required and `eventUris` caseExact ([`discovery.rs:202-216`](../../src/v2/schema/standard/discovery.rs#L202)). | `misimplemented` default truth and direct-update metadata; `missing` handlers. **#58** owns registry/discovery materialization; new **#48 capability/outcome workstream** binds executable facts; the RFC 9967 follow-up owns metadata correction. |
| <a id="a-30"></a>`A-30` `5-01` | Implementer/provider; username/password preparation and comparison; inbound/local. Apply RFC 7613 preparation, enforcement, comparison, and password policy before use/storage. | `shared` + `deployment`; prepared value/validation handoff + credential system | Filter/sort use ad hoc ASCII/lowercase comparison; `User.password` is a retained string and no PRECIS/password-consuming contract exists. | `missing`. **#59** owns prepared comparison values; **#60** owns password normalization/handoff; deployment owns policy, hashing/encryption, and protected storage. |
| <a id="a-31"></a>`A-31` `6-01`, `6.1-01`–`6.1-03`, `6.2-01` | Provider/deployment/client; multi-tenant deployment; local/inbound/outbound. Keep tenant resources/identifiers/authz isolated and define tenant discovery/addressing policy. | `adapter` + `deployment`; tenant-scoped subject/storage/router | No tenant context appears in public protocol inputs or results. Documentation alone assigns the concern. | `external` with missing typed context. **#48 security/adapter workstream** owns tenant context handoff; deployment owns isolation and addressing policy. |
| <a id="a-32"></a>`A-32` `7.1-01`, `7.2-01`–`7.2-04`, `7.3-01`, `7.4-01`–`7.4-05` | Client/provider/deployment; every protected HTTP request and selected token/cookie method; transport/operational. Forbid URI userinfo, require TLS/server identity, protect tokens/cookies, and apply authorization threats. | `shared` URI validation + `deployment`; URI type, TLS stack, credential operations | No Base URI/HTTP URI type rejects userinfo; transport and credential operation are outside the crate with no executable confirmation. | `missing` URI invariant and otherwise `external`. **#57** owns URI prohibition; deployment security workstream owns TLS/token/cookie evidence. |
| <a id="a-33"></a>`A-33` `7.5.1-01`, `7.5.2-01`–`7.5.2-04` | Provider/deployment; resource data at rest/in transit and authenticated access; operational. Apply confidentiality, integrity, access control, minimization, and encryption appropriate to sensitivity. | `adapter` + `deployment`; authorization/storage/logging/privacy policy | Projection and writeOnly validation are bounded safeguards; no storage/logging/access-control contract proves the duties. | `external`. Security/adapter workstream owns classification/redaction inputs; deployment owns encryption, storage, logging, and policy evidence. |
| <a id="a-34"></a>`A-34` `7.6-01`–`7.6-02` | Provider/deployment; anonymous access enabled; inbound/operational. Limit anonymous operations and mitigate abuse/data leakage. | `adapter` + `deployment`; anonymous policy, rate/resource controls | No anonymous-operation context or rate/abuse control SPI exists. | `external` and `missing` handoff. Security/adapter workstream owns explicit activation/context; deployment owns controls. |
| <a id="a-35"></a>`A-35` `7.7-01`–`7.7-03` | Provider; sensitive attribute retrieval/filtering; inbound/outbound. Detect sensitive filters, authorize them, and map refusal to the `sensitive` error without disclosing data. | `shared` + `adapter`; schema-aware filter classifier + authz + error outcome | `ScimType::Sensitive` exists, but no filter sensitivity classifier or authorization hook connects it to queries. Exact lowercase password removal can be bypassed by identity inconsistencies. | `missing`. **#56/#58/#60** supply identity/metadata/projection; new **#48 sensitive-query workstream** owns classification/outcome; adapter owns policy. |
| <a id="a-36"></a>`A-36` `7.8-01` | Client/provider; internationalized username/password comparison; inbound/local. Apply the RFC 7613 preparation and comparison rules imported by RFC 7644. | `crate` + `shared`; prepared string types/comparison | ASCII case folding and lowercase sort are not RFC 7613 preparation. | `missing`. **#59** owns comparison/preparation primitives; lifecycle/query workstreams consume them. |
| <a id="a-37"></a>`A-37` `8.1-01`, `8.2-01` | Implementer/IANA reviewer; registration/publication maintenance; informational. Preserve registered media type and SCIM schema-URI registrations. | `informational` + `crate`; constants/serialization + registry review | Media/schema constants are public and fixtures use them; live registry review is not a runtime behavior and canonical source closure remains incomplete. | `partial` representation. **#53** owns cross-RFC/IANA trace closure; no runtime work is implied by the informational row. |

## Material cross-cutting decisions

The matrix is the exact reconciliation; these are the decisions most likely to
be obscured by isolated helper tests.

1. **There is no protocol-engine operation executor.** The public module list
   exposes DTOs, parsers, validators, planners, and in-memory helpers but no
   CREATE/GET/PUT/PATCH/DELETE/search/Bulk dispatcher or typed result union
   ([`v2/mod.rs:3-22`](../../src/v2/mod.rs#L3)). Therefore endpoint claims stop
   at bounded helpers even when their unit tests are strong.
2. **Raw/decoded query ownership is undefined.** `ScimHttpRequest` retains a raw
   query, splits it on `&` and `=`, and passes undecoded pairs directly to
   `ListQuery` ([`request.rs:328-334`](../../src/v2/http/request.rs#L328)).
   Separately, `ListQuery::from_pairs` behaves as though names/values were
   decoded. No type prevents double decoding, treating `+` inconsistently, or
   validating before decoding.
3. **Filter compatibility choices are unlabelled.** Conventional logical
   precedence and nonnested value paths align with Held EIDs 4670/4690, not the
   reviewed Base profile. They need explicit, narrowly named opt-in policies if
   retained; they cannot silently redefine Base behavior.
4. **Projection's `returned=request` implementation is real but bounded.** The
   old hypothesis that it was absent is superseded by the registry projection
   tests and implementation. The remaining gap is composing the strict
   selector decision and projection into every authorized protocol response,
   not reimplementing `returned=request`.
5. **`/Me` unsupported means 501, not 404.** The reviewed baseline resolves the
   exact published outcome. Current code only recognizes the path, so neither
   unsupported nor direct/redirect behavior exists.
6. **ListResponse base and cursor shapes are conflated.** RFC 9865 conditionally
   permits cursor-specific omission; it does not make base RFC 7644
   `totalResults` universally optional. The current `Option` shape and
   cursor-shaped heuristic erase that activation boundary.
7. **Discovery is not capability truth.** A freely constructed/default DTO
   cannot establish that mounted, authorized, persistent operations exist.
   Defaults currently over-advertise multiple optional capabilities.
8. **In-memory atomicity is not storage atomicity.** PATCH cloning prevents a
   partially mutated local JSON value on helper failure. It does not prove
   authorization, concurrent-version checks, transaction rollback, or durable
   state.

## Prior hypothesis reconciliation

The ignored pre-ticket `plans/rfc7644` dossier was used only as a search index.
It is not included in this change, is not normative evidence, and none of its
conclusions was carried forward without rechecking the reviewed baseline and
audited SHA.

| Hypothesis area | Revalidated disposition |
|---|---|
| Raw/decoded query, absent operation executor, lifecycle headers, Base/cursor response conflation, readOnly rejection, PATCH/Bulk execution gaps, discovery truth, and PRECIS/security handoffs | Confirmed at the narrower boundaries and exact evidence recorded in A-01–A-37. |
| `/Me` unsupported outcome | Corrected: the reviewed published Base outcome is **501**, not the earlier 404 hypothesis; target recognition alone implements neither. |
| Projection `returned=request` | Corrected: registry projection implements and tests the bounded rule. The residual gap is strict selector choice and composition into every response. |
| Filter logical precedence and nested valuePath | Corrected against errata status: current conventional precedence/nonnested syntax correspond to Held EIDs 4670/4690 and are not silent Base corrections. |
| Unknown PATCH operation rejection | Narrowed: a producer restriction alone does not create a receiver rejection rule. A future extension policy must identify its independent processing/schema basis. |
| External authentication, authorization, tenancy, TLS, privacy, and storage duties | Corrected from any `not-applicable` shorthand to applicable adapter/deployment obligations requiring explicit terminal evidence. |
| RFC 9865 and RFC 9967 behavior | Narrowed to activation-scoped direct updates; optional cursor/async support must not alter Base defaults or imply unrelated SET conformance. |

## Errata and direct-update reconciliation

| Source | Current treatment and implementation consequence |
|---|---|
| Verified EIDs 6893, 7898, 7916, 8096, 8365 | Part of Base. The audit applies the corrected discovery ResourceType endpoint, error/Bulk response shape, and related text. DTO coverage exists for pieces, but operation outcomes remain partial or missing as classified above. |
| Reported EIDs 4978, 5050, 5295, 6010, 7319, 7322, 8057 | Hypotheses only. No runtime behavior or conformance claim is based solely on them; the relevant downstream workstream must recheck RFC Editor status at implementation time. |
| Held EIDs 4670, 4690, 7122, 8084, 8097, 8367 | Non-default compatibility candidates. Current filter precedence/valuePath behavior silently follows 4670/4690; PATCH path follows published attrPath rather than 7122; filtered-add no-match follows the reviewed strict Base decision rather than 8097. Any alternative requires a named, narrow opt-in policy. |
| RFC 9865 | Optional cursor pagination is partly represented, including fields/errors/discovery. It activates only when cursor behavior is used/advertised. Current shared request/response types blur Base and cursor shapes and have no cursor security/continuity executor. |
| RFC 9967 | Optional async metadata/helpers do not prove asynchronous execution. Discovery metadata for `securityEvents.asyncRequest` and `eventUris` contradicts the update's independently optional children and `eventUris` case-insensitive metadata. Other SET behavior is outside this RFC 7644 destination. |

## Tests, fixtures, features, and proof limits

- [`tests/rfc_examples.rs:451-473`](../../tests/rfc_examples.rs#L451)
  consumes all five `fixtures/rfc7644` files and calls the matching DTO
  validators. Those fixtures prove representative BulkRequest, Error,
  ListResponse, PatchOp, and SearchRequest shape only; they do not prove route,
  persistence, headers, authorization, execution, or exhaustive examples.
- [`tests/scim_v2_patch_fixtures.rs`](../../tests/scim_v2_patch_fixtures.rs)
  applies the reference PATCH corpus through the schema-free applier. It does
  not prove registry mutability, AttributeName identity, storage atomicity, or
  RFC-source provenance.
- [`tests/conformance_corpus.rs:12-71`](../../tests/conformance_corpus.rs#L12)
  executes active filter/path/projection/PATCH/Bulk cases and intentionally
  skips rows marked pending. Pending rows are explicit gap evidence, not
  passing conformance evidence.
- Focused integration tests cover query, filter, sort, projection, PATCH,
  Bulk, errors, ETags, conditionals, HTTP parsing, schema validation, and
  discovery DTOs. Several tests intentionally lock diagnosed behavior:
  count-above-limit rejection at [`list_query.rs:179`](../../tests/list_query.rs#L179),
  total omission without cursor at [`list_query.rs:1013`](../../tests/list_query.rs#L1013),
  and Create/Replace readOnly rejection at [`validation.rs:780`](../../tests/validation.rs#L780).
- Default features are empty and `http` is optional
  ([`Cargo.toml:31-44`](../../Cargo.toml#L31)); the compatibility facade forwards
  `http`, `testkit`, and `json-schema`
  ([`crates/scim-rs/Cargo.toml:19-27`](../../crates/scim-rs/Cargo.toml#L19)).
  No/default/all-feature builds are therefore separate required evidence.
- No new runtime test or fixture is appropriate in this audit-only PR: runtime
  behavior is intentionally unchanged, every report claim points to existing
  positive, negative, or pending evidence, and adding an expected wire artifact
  would falsely imply that a diagnosed outcome had been implemented. Each
  affected trace record repeats this ticket-valid reason.

## Affected RFC record inventory

| Record | Why affected | Audit-only evidence treatment |
|---|---|---|
| [`rfc7644.md`](../../docs/rfcs/rfc7644.md) | Target standard; replaces initial reconnaissance with the exact audited revision and this report. | No new fixture/test: the report inventories existing evidence and gaps without changing behavior. |
| [`rfc7643.md`](../../docs/rfcs/rfc7643.md) | RFC 7644 incorporates its schema, mutability, returned, required, caseExact, primary, meta, discovery, and privacy semantics. | No new fixture/test: cross-RFC boundary note only; issue 51 evidence remains authoritative for RFC 7643 current behavior. |
| [`rfc9865.md`](../../docs/rfcs/rfc9865.md) | Direct update changes query/ListResponse/error/search/sort/discovery behavior when cursor pagination activates. | No new fixture/test: this audit diagnoses the Base/cursor conflation; implementation belongs to a later slice. |
| [`rfc9967.md`](../../docs/rfcs/rfc9967.md) | Direct update adds optional async request/discovery behavior and exposes a discovery metadata conflict. | No new fixture/test: this audit records existing metadata evidence; correcting it is outside this audit-only slice. |

No other RFC record is affected: the seventeen normative references are
incorporated boundaries within RFC 7644, not newly implemented or newly audited
standalone standards in this ticket.

## Executable follow-up ownership

The map controller should preserve dependencies rather than create one broad
“RFC 7644” implementation ticket.

| Workstream | Exact responsibility | Existing dependency / scheduling owner |
|---|---|---|
| Trace/source closure | Promote the reviewed source, reference, update, errata, and candidate denominator into canonical cards only after required review. | [#53](https://github.com/salasebas/scimera/issues/53) |
| Raw/decoded/validated values | Resource and message state boundaries used before operation processing. | [#55](https://github.com/salasebas/scimera/issues/55) |
| Identity and URI foundations | AttributeName identity/collisions; URI/Base URI/reference/resource-ID/version-root types. | [#56](https://github.com/salasebas/scimera/issues/56), [#57](https://github.com/salasebas/scimera/issues/57) |
| Registry and value semantics | Validated Schema/ResourceType registry, discovery materialization, scalar/null/numeric/string/PRECIS semantics. | [#58](https://github.com/salasebas/scimera/issues/58), [#59](https://github.com/salasebas/scimera/issues/59) |
| Lifecycle state | Operation normalization, prior/effective state, returned projection, password handoff, CREATE/PUT state transition. | [#60](https://github.com/salasebas/scimera/issues/60) |
| HTTP dispatcher/outcomes | Base/versioned targets, method legality, decoded query contract, media defaults, Location/ETag/empty bodies, `/Me`, discovery, SCIM/HTTP error alignment. | New child workstream to be scheduled by [#48](https://github.com/salasebas/scimera/issues/48) after #55/#57/#60 foundations. |
| Query engine | Authorized root/type scope, full filter prevalidation/profile, evaluation, sort, pagination, projection, SearchRequest, distinct Base/cursor ListResponse, zero/tooMany outcomes. | New child workstream under #48 after #56/#58/#59/#60. |
| PATCH engine | Validated PatchOp entry point, exact add/remove/replace semantics, named held-errata policies, final errors, persisted atomic outcome. | New child workstream under #48 after #55/#56/#59/#60. |
| Bulk engine | Raw-byte boundary, registry-backed paths, bulkId reference substitution, cycle/failure policy, normal-operation dispatch, per-op errors/results. | New child workstream under #48 after HTTP/PATCH and #57/#58. |
| Security/deployment contract | Subject/grant/scope/authz/tenant/sensitive-query inputs and challenge outcomes; TLS, token, cookie, isolation, rate, storage, logging evidence. | New shared adapter/deployment workstream under #48; deployment evidence remains outside crate tests. |
| Updating RFC corrections | RFC 9865 cursor behavior and RFC 9967 async/discovery metadata remain activation-scoped and independently traceable. | Dedicated update-RFC slices scheduled by #48; do not fold optional updates into Base defaults. |

## Risk-ranked implementation blockers and human review

1. **P0 — false operation/capability boundaries:** no typed executor/outcome while
   default discovery advertises PATCH, Bulk, filter, sort, and ETag.
2. **P0 — ambiguous input identity:** raw-vs-decoded query, fragmented
   AttributeName/URI identity, and version-root ambiguity contaminate every
   downstream operation.
3. **P0 — lifecycle/security correctness:** Create/PUT readOnly handling, prior
   state, authorization, tenant context, sensitive filtering, headers, and
   persisted atomicity are missing or misimplemented.
4. **P1 — query and response semantics:** published filter Base behavior,
   numeric/PRECIS comparison, count handling, SearchRequest required schema,
   and Base/cursor ListResponse shape need correction.
5. **P1 — PATCH/Bulk completeness:** useful in-memory/planning primitives exist,
   but replacement semantics, duplicates, registry paths, references, cycles,
   failure accounting, and terminal results are incomplete.
6. **P1 — update isolation:** RFC 9865 and RFC 9967 optional activation must not
   silently relax Base shapes or advertise unavailable async behavior.

Required human decisions remain: approve the exact downstream workstream
partition and dependency order; decide whether Held EIDs 4670, 4690, 8097, or
other held behavior will be offered as named opt-in compatibility policies;
approve PUT omission policy and query-selector strictness; and independently
review this audit before promoting canonical trace cards or conformance claims.
This ticket does not make those decisions by changing runtime defaults.

## Verification record

The final PR description records exact command results against the committed
head for the repository-required focused and full gates. Because this file is
part of that head, embedding a self-referential head SHA or post-commit check
transcript here would be stale by construction.
