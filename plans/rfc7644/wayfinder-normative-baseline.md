# RFC 7644 normative and errata baseline

Status: research resolution candidate for
[Establish the exhaustive RFC 7644 normative and errata baseline](https://github.com/salasebas/scimera/issues/50).
It is not the canonical `docs/rfcs/rfc7644.md` inventory and has not received
the independent semantic review required to promote that inventory.  Its
purpose is to freeze the literal source facts from which requirement cards and
implementation tickets can be derived.

Audit date: 2026-07-26.

## Boundary and audit method

The conformance target is RFC 7644 at `scimera`'s protocol-engine boundary.
The crate may own wire types, URI/path/filter syntax, parsing, validation,
operation semantics, typed HTTP-neutral outcomes, and adapter contracts.  It
does not own route mounting, authentication, authorization, persistence,
tenant isolation, TLS operation, secret storage, or an end-to-end SCIM
service.  Those duties remain `adapter`, `deployment`, or `shared`; they are
not erased merely because the crate cannot enforce them.

The audit used the following procedure.

1. Read the complete [published RFC 7644 text](https://www.rfc-editor.org/rfc/rfc7644.html),
   including every table, ABNF production, example context, security section,
   reference, and back-matter part.
2. Reconcile an uppercase-keyword sweep with a manual pass for binding prose,
   ABNF, tables, cardinality, message shapes, and definitions without BCP 14
   keywords.  Lowercase `must`, `should`, and `may` were not mechanically
   promoted; only binding prose is retained as `unkeyed-normative`.
3. Check the [RFC Editor metadata](https://www.rfc-editor.org/info/rfc7644)
   for standards-track updates and the complete
   [RFC 7644 errata catalog](https://www.rfc-editor.org/errata/rfc7644).
4. Follow only the portions of normative references that RFC 7644 actually
   incorporates.  The exact versions cited by RFC 7644 remain the baseline;
   successor documents do not silently replace them.
5. Assign actor, direction, activation condition, owner, enforcement point,
   and outcome before discussing implementation.

The downloaded RFC Editor TXT artifacts used for the literal pass had these
SHA-256 values: RFC 7644
`b9078e016c98b86934a23c80926b74fc8b59885ab2943729ec2493c17488a09b`,
RFC 9865
`ed56d0cf69e82c757480a42df4c68f3c636647493cfb3e9f8f12ceea158edc6d`,
and RFC 9967
`c6dbda036453b2629327005e247ba073666cb39c6ca8e4f1c78d05e860b9b543`.

## Authoritative source set

| Source | Status and incorporated scope |
|---|---|
| [RFC 7644](https://www.rfc-editor.org/rfc/rfc7644.html) | Proposed Standard; the base protocol text. Section 1.2 invokes RFC 2119, not the later RFC 8174 formulation. |
| [RFC 7644 metadata](https://www.rfc-editor.org/info/rfc7644) | Records RFC 9865 and RFC 9967 as the only current updates. |
| [RFC 7644 errata](https://www.rfc-editor.org/errata/rfc7644) | Eighteen records reconciled individually below. |
| [RFC 9865](https://www.rfc-editor.org/rfc/rfc9865.html) | Standards-track update adding optional cursor pagination to RFC 7644 query, ListResponse, error, POST search, sorting, and discovery structures. Its rules activate only when cursor pagination is used, except that a provider supporting both methods must select a default. |
| [RFC 9967](https://www.rfc-editor.org/rfc/rfc9967.html) | Standards-track update adding optional asynchronous SCIM requests and related discovery. Its RFC 7644 impact activates when `Prefer: respond-async`/asynchronous processing is supported or used. Other SET/event behavior is outside this map's implementation destination. |

### Incorporated normative references

RFC 7644 Section 9.1 lists the following normative references.  “Boundary”
below is the portion imported by RFC 7644, not the whole referenced document.

| Reference | Incorporated boundary |
|---|---|
| [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) | Meaning of uppercase requirement keywords in RFC 7644 §1.2. |
| [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629.html) | UTF-8 encoding used by §3.8. |
| [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986.html#section-2.1) | Percent-encoding in §1.2, Base URI syntax in §1.3, URI ABNF imported by §3.4.2.2, and the HTTP-userinfo prohibition imported through RFC 7230 in §7.1. |
| [RFC 5234](https://www.rfc-editor.org/rfc/rfc5234.html) | ABNF semantics and `ALPHA`/`DIGIT` rules used by the filter and PATCH-path grammars. |
| [RFC 5246](https://www.rfc-editor.org/rfc/rfc5246.html) | TLS 1.2 support in §7.2 and optional client authentication context in §2. |
| [RFC 5789](https://www.rfc-editor.org/rfc/rfc5789.html) | HTTP PATCH method semantics used by §3.5; SCIM's payload and atomic-operation rules remain in RFC 7644. |
| [RFC 6125](https://www.rfc-editor.org/rfc/rfc6125.html) | TLS server-identity verification required by §7.2. |
| [RFC 6749](https://www.rfc-editor.org/rfc/rfc6749.html) | Optional OAuth framework and scope/token-refresh context in §§2, 2.1, 7.3, 7.4, and 7.6. |
| [RFC 6750](https://www.rfc-editor.org/rfc/rfc6750.html) | Optional bearer-token use and its entropy/security context in §§2 and 7.4. |
| [RFC 7159](https://www.rfc-editor.org/rfc/rfc7159.html) | JSON object, value, number, string, request/response, and filter-comparison-value syntax. |
| [RFC 7230](https://www.rfc-editor.org/rfc/rfc7230.html) | HTTP message/URI foundation and the §2.7.1 userinfo prohibition explicitly applied by RFC 7644 §7.1. |
| [RFC 7231](https://www.rfc-editor.org/rfc/rfc7231.html) | HTTP method, media negotiation, response-status, and redirect semantics cited throughout §§3.2, 3.8, and 3.12. |
| [RFC 7232](https://www.rfc-editor.org/rfc/rfc7232.html) | ETag and conditional request semantics in §§3.7 and 3.14. |
| [RFC 7235](https://www.rfc-editor.org/rfc/rfc7235.html#section-4.1) | Standard HTTP authentication and `WWW-Authenticate` behavior in §2. |
| [RFC 7538](https://www.rfc-editor.org/rfc/rfc7538.html) | HTTP 308 semantics in §§3.11 and 3.12. |
| [RFC 7613](https://www.rfc-editor.org/rfc/rfc7613.html#section-3) | Username/password preparation, enforcement, and comparison rules imported by §5; §5 also imports RFC 7613 §4 comparison. |
| [RFC 7643](https://www.rfc-editor.org/rfc/rfc7643.html) | Resource/schema definitions; `schemas`, mutability, returned, required, `caseExact`, primary, discovery shapes, `meta`, and privacy rules used throughout RFC 7644. |

RFC 7564, RFC 7521, RFC 7525, RFC 6819, RFC 6902, RFC 6265,
OpenSearch, and the other Section 9.2 entries are informative references in
RFC 7644.  A sentence in RFC 7644 can still impose an RFC 7644 duty while
citing one of them, but the citation does not import that document's entire
conformance model.

## Definitions and fixed protocol vocabulary

| Locator | Term or shape | Baseline meaning | Owner |
|---|---|---|---|
| [§1](https://www.rfc-editor.org/rfc/rfc7644.html#section-1) | SCIM protocol | Application-level HTTP protocol for creating, modifying, retrieving, and discovering core, custom, and extended identity resources. | `informational` |
| [§1.3](https://www.rfc-editor.org/rfc/rfc7644.html#section-1.3) | Base URI | URL root relative to which SCIM paths are defined; it cannot contain a query component. | `shared` configuration/URI invariant |
| [§3.1](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | SCIM resource | JSON object governed by RFC 7643 schemas and operated on through the RFC 7644 HTTP protocol. | `crate` representation plus `adapter` operation |
| [§3.1](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | SCIM message | JSON object conveying protocol request/response parameters; its schema URN is in the `urn:ietf:params:scim:api:` namespace and is not discoverable through `/Schemas`. | `crate` |
| [§3.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | Standard methods and endpoints | GET retrieves, POST creates/searches/optionally bulks, PUT replaces, PATCH partially modifies, DELETE deletes; Tables 1–2 bind the standard endpoint-operation vocabulary. | `shared` |
| [§3.4.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | ListResponse | Message schema `urn:ietf:params:scim:api:messages:2.0:ListResponse` with `totalResults`, conditional `Resources`, and pagination metadata. | `crate` shape, `adapter` values |
| [§3.4.2.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | Filter | Case-insensitive attribute/operator language defined by Tables 3–5 and Figure 1 ABNF; value comparison remains schema-type and `caseExact` aware. | `crate` parse/evaluate, `adapter` dataset |
| [§3.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | PATCH | Optional atomic sequence of `add`, `remove`, or `replace` operations using the PatchOp message schema and SCIM path grammar. | `shared` |
| [§3.7](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | Bulk | Optional collection of POST/PUT/PATCH/DELETE operations, identified by BulkRequest/BulkResponse schemas, with per-operation results. | `shared` |
| [§3.10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.10) | Attribute notation | Optional schema-URN prefix plus attribute name and dotted sub-attribute; every identity facet is case-insensitive. | `crate` |
| [§3.12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | SCIM Error | JSON message schema `urn:ietf:params:scim:api:messages:2.0:Error`; `status` is a required JSON string, `scimType` and `detail` are optional. | `crate` shape, `shared` outcome |
| [§6](https://www.rfc-editor.org/rfc/rfc7644.html#section-6) | Tenant | Service-provider-defined resource partition associated with one or more clients; RFC 7644 deliberately defines no tenancy scheme. | `deployment` |

## Exhaustive section-by-section obligation baseline

Each row is an independently actionable candidate.  `Direction` describes the
protocol direction at the crate boundary.  `operation` includes stateful
processing; `adapter-contract` means the crate can expose the decision or data
but cannot prove end-to-end execution.  `Level` preserves the RFC's original
uppercase token in lowercase (`shall` and `required` canonicalize to `must`;
`optional` canonicalizes to `may`) or records `unkeyed-normative`.  A combined
level means the row summarizes a tightly coupled choice containing both source
keywords; canonical cards should split it if the outcomes can be tested
independently.

### Sections 1 and 2: notation, URI root, authentication, and authorization

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [1.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-1.2) | `must` | Implementer; outbound URI; whenever forming a URL | `shared` · serialization/adapter-contract | Percent-encode URL components according to RFC 3986 §2.1; examples are intentionally unencoded and are not wire fixtures. |
| [1.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-1.3) | `must-not` | Service configuration; local; whenever defining a Base URI | `shared` · validation/adapter-contract | Reject or make unrepresentable a Base URI containing a query component. |
| [1.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-1.3) | `may` | Client; outbound request; when building from a Base URI | `crate` · serialization | Append path and query components. |
| [1.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-1.3) | `may` | Client; outbound request; when versioned roots are desired | `shared` · serialization/adapter-contract | Add a version segment, subject to §3.13. |
| [2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `may` | Service provider; transport; when mutual TLS is configured | `deployment` · documentation | Request TLS client authentication. |
| [2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `may` | Client/service provider; transport; when bearer authentication is selected | `deployment` · documentation | Use bearer tokens only in combination with TLS and a token framework such as OAuth 2.0. |
| [2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `should-not` | Token issuer/deployment; local; when issuing bearer tokens | `deployment` · documentation | Avoid tokens based on weak/no authentication except a justified narrow use such as a one-time anonymous-registration token. |
| [2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `unkeyed-normative` | Service provider; inbound authentication; when bearer tokens are accepted | `deployment` · adapter-contract/documentation | Have a mechanism to validate, parse, or introspect the token for authentication and authorization data; the token system owns the method. |
| [2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `may` | JavaScript client/service provider; transport; when cookie authentication is selected | `deployment` · documentation | Exchange understood authentication-state cookies over TLS and apply §7.4. |
| [2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `should` | Implementer; authentication; when HTTP Basic is used | `deployment` · documentation | Combine Basic authentication with other factors. |
| [2-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `shall` | Service provider; outbound error/challenge; when advertising HTTP authentication | `adapter` · adapter-contract | Indicate supported schemes with `WWW-Authenticate` as required by RFC 7235 §4.1. |
| [2-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `must` | Service provider; inbound operation; for an authenticated client | `adapter` · adapter-contract | Map the client to an access-control policy governing resource retrieval/update. |
| [2-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `must` | Service provider; inbound operation; for the unique authenticated client | `adapter` · adapter-contract | Map the client to a security subject. |
| [2-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-2) | `should` | Service provider; inbound authorization; for every request | `adapter` · adapter-contract | Consider the requesting subject and whether the action is appropriate for the affected resource. |
| [2.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-2.1) | `should` | Implementer; authorization; when bearer/PoP tokens represent a grant | `adapter` · adapter-contract | Consider grant type and authorized scopes in local access-control decisions. |
| [2.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-2.1) | `should` | Implementer; authorization; when bearer/PoP tokens represent a grant | `adapter` · adapter-contract | Map the appropriate security subject or subjects from the grant. |
| [2.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-2.1) | `must` | Implementer; authorization security; when OAuth authorization tokens are used | `deployment` · documentation | Account for RFC 7521 §8 client-authorization threats and countermeasures. |
| [2.1-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-2.1) | `must` | Implementer; authorization security; when another token format/framework is used | `deployment` · documentation | Account for comparable threats, especially those in the selected token specification. |
| [2.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-2.2) | `may` | Service provider; inbound authorization; when deployment policy permits | `deployment` · adapter-contract | Accept bounded anonymous operations, with §7.6 security treatment activated. |

### Sections 3.1–3.3.1: common messages, endpoints, and create

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [3.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `unkeyed-normative` | Resource producer/consumer; wire; for every SCIM resource | `crate` · parse/serialization/validation | Represent the resource as a JSON object with a `schemas` list identifying the included RFC 7643 schemas. |
| [3.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `must` | SCIM message producer; outbound serialization; for every protocol message | `crate` · validation/serialization | Use a message-schema URI whose namespace begins `urn:ietf:params:scim:api:`. |
| [3.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `shall-not` | Service provider; discovery response; for protocol-message schemas in that namespace | `shared` · operation/adapter-contract | Do not expose those message schemas through `/Schemas`. |
| [3.1-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `unkeyed-normative` | Service provider; inbound processing; for every request | `shared` · validation/operation | Interpret the request against the provider's schema and the operation-specific processing rules, not generic document-schema validation. |
| [3.1-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `should-not` | Client; inbound response; after submitting a representation | `informational` · documentation | Do not assume the response echoes exactly the submitted schema and values. |
| [3.1-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.1) | `shall` | Service provider; outbound response; whenever returning a resource | `shared` · operation/serialization | Reflect resource state as interpreted by the service provider. |
| [3.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `unkeyed-normative` | Client/service provider; request routing; for standard resources and discovery | `adapter` · adapter-contract | Bind the method/endpoint matrix in Tables 1–2, including `/Users`, `/Groups`, `/Me`, `/ServiceProviderConfig`, `/ResourceTypes`, `/Schemas`, `/Bulk`, and `[prefix]/.search`. |
| [3.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `should` | Service provider; route definition; when exposing an extended resource | `adapter` · adapter-contract | Default the endpoint name to the resource name pluralized with `s`. |
| [3.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `should` | Client; discovery; before addressing extended resources | `adapter` · documentation | Discover endpoints through `/ResourceTypes` instead of guessing pluralization. |
| [3.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `must-not` | Client/service provider; PUT operation; always | `shared` · validation/operation | Never use PUT to create a new resource. |
| [3.2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `unkeyed-normative` | Client/adapter; outbound request; for all operations | `adapter` · adapter-contract | Use the method semantics of RFC 7231 §4.3 on a target derived from the Base URI. |
| [3.2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `unkeyed-normative` | Service provider; outbound response; when a response has a body | `shared` · serialization/adapter-contract | Return the body as JSON. |
| [3.2-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `should` | Service provider; outbound failure; when an error has an HTTP status | `adapter` · adapter-contract | Transmit the error through the HTTP status when possible. |
| [3.2-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.2) | `should` | Service provider; outbound failure; when returning an error body | `shared` · serialization/adapter-contract | Include the status in the SCIM error body as defined by §3.12. |
| [3.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `unkeyed-normative` | Client; outbound create; when creating a resource | `adapter` · adapter-contract | POST to the endpoint discovered for the target resource type. |
| [3.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `shall` | Service provider; inbound create; for submitted attributes | `shared` · validation/operation | Apply all create mutability rules that follow. |
| [3.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `shall` | Service provider; inbound create; when request contains `readOnly` attributes | `crate` · operation | Ignore those values rather than rejecting or persisting them. |
| [3.3-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `may` | Service provider; inbound create; when `readWrite` attributes are omitted | `shared` · operation/adapter-contract | Treat them as not asserted. |
| [3.3-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `may` | Service provider; local create; for a non-asserted attribute | `adapter` · adapter-contract | Assign a default in final state. |
| [3.3-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `may` | Service provider; local create; when deciding defaults for omitted attributes | `adapter` · adapter-contract | Consider whether the client could access all resource attributes. |
| [3.3-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `may` | Client; outbound create; when clearing a default/existing conceptual value | `crate` · serialization | Send `null` for a single-valued attribute or `[]` for a multi-valued one. |
| [3.3-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `shall` | Service provider; outbound create response; on successful creation | `shared` · operation/adapter-contract | Return HTTP 201 Created. |
| [3.3-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `should` | Service provider; outbound create response; on successful creation | `shared` · serialization/adapter-contract | Include the provider's complete created representation. |
| [3.3-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `shall` | Service provider; outbound create response; on successful creation | `adapter` · adapter-contract | Put the created resource URI in `Location`. |
| [3.3-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `shall` | Service provider; outbound create representation; on successful creation | `shared` · serialization/adapter-contract | Put the same created resource URI in `meta.location`. |
| [3.3-12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3) | `must` | Service provider; outbound create failure; when uniqueness conflicts with existing/reserved data | `shared` · operation/adapter-contract | Return HTTP 409 with `scimType: uniqueness`. |
| [3.3.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3.1) | `shall` | Service provider; create operation/serialization; after adding at a resource endpoint | `shared` · operation/serialization | Set `meta.resourceType` to the resource type corresponding to that endpoint. |

### Sections 3.4–3.4.3: retrieval, query, filter, sort, pagination, projection, and POST search

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [3.4-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4) | `may` | Client/service provider; retrieval; when choosing retrieval form | `adapter` · adapter-contract | Retrieve by opaque unique URL or by query. |
| [3.4-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4) | `unkeyed-normative` | Service provider; outbound resource; by default | `crate` · operation/serialization | Return attributes whose RFC 7643 `returned` value is `always` or `default`. |
| [3.4.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.1) | `unkeyed-normative` | Client; outbound retrieval; when resource identifier is known | `adapter` · adapter-contract | GET the resource endpoint path with its identifier. |
| [3.4.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.1) | `unkeyed-normative` | Service provider; outbound retrieval; when the resource exists | `shared` · serialization/adapter-contract | Return HTTP 200 with the resource in the body. |
| [3.4.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `may` | Client; outbound query; when selecting scope | `adapter` · adapter-contract | Query a single resource, resource-type endpoint, or Base URI. |
| [3.4.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `may` | Service provider; inbound query; when extending query syntax | `shared` · parse/adapter-contract | Support additional query parameters. |
| [3.4.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `should` | Service provider; inbound query; for unknown query parameters | `crate` · parse/operation | Ignore rather than reject them for versioning compatibility. |
| [3.4.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `must` | Service provider; outbound query response; always | `crate` · validation/serialization | Identify the response with the ListResponse schema URI. |
| [3.4.2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `required` | Service provider; outbound query response; always | `shared` · validation/serialization | Include non-negative `totalResults` representing the entire matching set under base RFC 7644. RFC 9865 conditionally permits omission for cursor pagination. |
| [3.4.2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `required` | Service provider; outbound query response; when `totalResults` is non-zero | `crate` · validation/serialization | Include multi-valued `Resources`; pagination may make it a subset. |
| [3.4.2-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `required` | Service provider; outbound query response; when returning a partial page | `crate` · validation/serialization | Include 1-based `startIndex` for index pagination. |
| [3.4.2-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `required` | Service provider; outbound query response; when returning a partial page | `crate` · validation/serialization | Include `itemsPerPage`. |
| [3.4.2-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2) | `shall` | Service provider; outbound query response; when no resource matches | `shared` · operation/serialization | Return HTTP 200 and `totalResults: 0`. |
| [3.4.2.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.1) | `shall` | Service provider; local query scope; for a Base-URI/root query | `adapter` · adapter-contract | Include all resource types, subject to filtering. |
| [3.4.2.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.1) | `may` | Client; outbound root query; when restricting resource types | `crate` · serialization | Filter on `meta.resourceType`. |
| [3.4.2.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.1) | `shall` | Service provider; outbound query failure; when result volume is too large to calculate/process | `shared` · operation/adapter-contract | Return HTTP 400 with `scimType: tooMany`. |
| [3.4.2.1-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.1) | `must` | Service provider; local query; when scope includes multiple resource types | `shared` · operation | Apply §3.4.2.2 filter semantics. |
| [3.4.2.1-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.1) | `shall` | Service provider; filter evaluation; when an attribute is undefined for one candidate resource type | `crate` · operation | Treat it as having no value, making presence/equality false. |
| [3.4.2.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `optional` | Service provider; capability activation; when filter support is selected | `shared` · configuration/adapter-contract | Expose filtering intentionally and advertise it in ServiceProviderConfig. |
| [3.4.2.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Client; outbound query; when filtering is advertised | `crate` · serialization | Send a `filter` query parameter. |
| [3.4.2.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `shall` | Service provider; outbound query response; when a filter is specified | `shared` · operation | Return only resources for which the filter evaluates true. |
| [3.4.2.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `unkeyed-normative` | Filter parser/evaluator; inbound/local; always | `crate` · parse/operation | Compare attribute names and operators case-insensitively. |
| [3.4.2.2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Client/parser; wire/parse; when `filter` is present | `crate` · parse/validation | Require at least one valid expression. |
| [3.4.2.2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Client/parser; wire/parse; for each expression | `crate` · parse/validation | Require an attribute name, then an attribute operator, with a value when the operator requires one. |
| [3.4.2.2-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Client/parser; wire/parse; for compound filters | `crate` · parse | Combine expressions with `and`, `or`, and `not`, and group using parentheses. |
| [3.4.2.2-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `unkeyed-normative` | Evaluator; local; for `eq`, `ne`, `co`, `sw`, `ew`, or `pr` | `crate` · operation | Apply the exact Table 3 equality, inequality, substring, prefix, suffix, and non-empty/non-null presence semantics. |
| [3.4.2.2-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `unkeyed-normative` | Evaluator; local; for `gt`, `ge`, `lt`, or `le` on String/DateTime/integer | `crate` · operation | Compare lexicographically, chronologically, or numerically according to schema type and the requested relation. |
| [3.4.2.2-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `shall` | Service provider; outbound filter failure; when an ordering operator targets Boolean/Binary | `crate` · validation/operation | Fail with HTTP 400 and `scimType: invalidFilter`. |
| [3.4.2.2-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `unkeyed-normative` | Evaluator; local; for logical operators | `crate` · operation | `and` requires both true, `or` either true, and `not` negates its expression. |
| [3.4.2.2-12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Client/parser; wire/parse; when changing precedence | `crate` · parse | Use parentheses for grouping. |
| [3.4.2.2-13](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Service provider; capability activation; when complex value filters are supported | `crate` · configuration/parse/operation | Accept bracketed complex-attribute filters. |
| [3.4.2.2-14](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Evaluator; local; when a bracketed value filter is used | `crate` · operation | Apply all bracketed predicates to the same value of the immediately preceding parent attribute. |
| [3.4.2.2-15](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Parser; inbound; for text inside brackets | `crate` · parse/validation | Require a valid filter over sub-attributes of that parent. |
| [3.4.2.2-16](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Parser/evaluator; inbound/local; within complex filters | `crate` · parse/operation | Support nested expressions subject to the published ABNF and the held errata disposition. |
| [3.4.2.2-17](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Parser; inbound; for every filter | `crate` · parse | Conform to Figure 1 ABNF, importing JSON `compValue`, RFC 5234 `ALPHA`/`DIGIT`, and RFC 3986 `URI`. |
| [3.4.2.2-18](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Evaluator; local; for every filter | `crate` · operation | Use published precedence: grouping, then logical (`not`, `and`, `or`), then attribute operators. EID 4670 is held, not verified. |
| [3.4.2.2-19](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `unkeyed-normative` | Evaluator; local; when the target attribute is multi-valued | `crate` · operation | Match the resource if any value satisfies the criterion. |
| [3.4.2.2-20](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Client/parser; wire/parse; when filtering a complex attribute | `crate` · validation | Use a fully qualified sub-attribute path in standard attribute notation. |
| [3.4.2.2-21](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `shall` | Service provider; filter evaluation; when comparing a defaulted attribute | `shared` · operation/adapter-contract | Use the value returned to the client that last created or modified that attribute. |
| [3.4.2.2-22](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Service provider; capability activation; when adding filter operations | `crate` · configuration/parse/operation | Support operators beyond the standard set without weakening standard behavior. |
| [3.4.2.2-23](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `must` | Service provider; outbound filter failure; when the requested operator is unknown/unsupported | `crate` · parse/operation | Decline filtering and return HTTP 400, `invalidFilter`, and an appropriate human-readable detail. |
| [3.4.2.2-24](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `shall` | Evaluator; local; when comparing String attributes | `crate` · operation | Determine case sensitivity from RFC 7643 `caseExact`. |
| [3.4.2.2-25](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.2) | `may` | Client; outbound query; when selecting schemas/extensions | `crate` · serialization | Filter using the `schemas` attribute. |
| [3.4.2.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3) | `optional` | Service provider; capability activation; when sort support is selected | `shared` · configuration/adapter-contract | Expose sorting intentionally and advertise it in ServiceProviderConfig. |
| [3.4.2.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3) | `shall` | Service provider; local query; when `sortBy` is present | `shared` · operation | Use the specified attribute to order returned resources. |
| [3.4.2.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3) | `unkeyed-normative` | Sorter; local; when sorting singular/multi-valued/complex attributes or missing data | `crate` · operation | Use the singular value; otherwise the primary or first multi-value; require a complex sub-attribute path; place missing values last ascending/first descending. |
| [3.4.2.3-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3) | `shall` | Sorter; local; when `sortBy` exists and `sortOrder` is absent | `crate` · operation | Default to ascending. |
| [3.4.2.3-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.3) | `must` | Sorter; local; whenever sorting | `crate` · operation | Sort by attribute type; use case-insensitive or case-sensitive Unicode alphabetic order according to `caseExact`, with no locale implied. |
| [3.4.2.4-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `must` | Client; inbound pages; when using index pagination | `adapter` · documentation | Tolerate inconsistent results because pagination is stateless. |
| [3.4.2.4-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `shall` | Service provider; inbound query; when `startIndex < 1` | `crate` · operation | Interpret it as 1. |
| [3.4.2.4-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `shall` | Service provider; inbound query; when `count < 0` | `crate` · operation | Interpret it as 0. |
| [3.4.2.4-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `unkeyed-normative` | Service provider; outbound query; when `count == 0` | `shared` · operation/serialization | Return no resources but still return `totalResults`. |
| [3.4.2.4-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `must-not` | Service provider; outbound query; when a non-negative `count` is specified | `shared` · operation | Return more resources than requested. |
| [3.4.2.4-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `may` | Service provider; outbound query; when `count` is specified | `shared` · operation | Return fewer resources. |
| [3.4.2.4-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.4) | `unkeyed-normative` | Service provider; outbound page; always | `crate` · validation/serialization | Encode `itemsPerPage` and `totalResults` as non-negative integers and `startIndex` as a 1-based index. |
| [3.4.2.5-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.5) | `must` | Service provider; inbound retrieval/query; always | `shared` · operation | Support both optional client parameters `attributes` and `excludedAttributes`. |
| [3.4.2.5-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.5) | `must` | Client/parser; wire/parse; when `attributes` is present | `crate` · parse/validation | Require every requested name to use standard attribute notation. |
| [3.4.2.5-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.5) | `shall` | Service provider; outbound projection; when `excludedAttributes` is present | `crate` · operation | Never suppress an attribute whose RFC 7643 `returned` value is `always`. |
| [3.4.2.5-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.2.5) | `must` | Client/parser; wire/parse; when `excludedAttributes` is present | `crate` · parse/validation | Require every excluded name to use standard attribute notation. |
| [3.4.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `may` | Client; outbound query; when avoiding query parameters in a URI | `adapter` · adapter-contract | POST a SearchRequest to a valid endpoint ending `/.search`. |
| [3.4.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `shall` | Adapter; inbound dispatch; when POST target ends `/.search` | `adapter` · adapter-contract | Treat the request as a query, not create. |
| [3.4.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `must` | Client/parser; wire/parse; for every POST query body | `crate` · validation/serialization | Identify it with the SearchRequest schema URI. |
| [3.4.3-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `optional` | Client/parser; wire/parse; when SearchRequest members are present | `crate` · parse/validation | Permit `attributes`, `excludedAttributes`, `filter`, `sortBy`, `sortOrder`, `startIndex`, and `count`; enforce their §3.4.2 semantics and standard notation. |
| [3.4.3-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `shall` | Service provider; outbound projection; when POST search has `excludedAttributes` | `crate` · operation | Preserve attributes with `returned: always`. |
| [3.4.3-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `must` | Parser; inbound; when POST search has `filter` | `crate` · parse/validation | Require a valid §3.4.2.2 filter expression. |
| [3.4.3-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `shall` | Service provider; local query; when POST search has `sortBy` | `shared` · operation | Use that attribute to order results. |
| [3.4.3-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.4.3) | `unkeyed-normative` | Service provider; outbound POST-search response; after processing | `shared` · operation/serialization | Return a §3.4.2 ListResponse. |

### Sections 3.5–3.6: PUT, PATCH, and DELETE lifecycle

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [3.5-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5) | `must` | Implementer/service provider; capability; always | `shared` · adapter-contract/operation | Support HTTP PUT with RFC 7231 and §3.5.1 semantics. |
| [3.5-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5) | `should` | Implementer/service provider; capability; by default | `shared` · configuration/adapter-contract | Support optional HTTP PATCH for partial updates and advertise actual support. |
| [3.5.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `must-not` | Client/service provider; PUT operation; always | `shared` · validation/operation | Do not create a new resource through PUT. |
| [3.5.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `may` | Client; outbound PUT; when sending replacement state | `crate` · serialization | Include all attributes regardless of mutability; the service provider applies mutability rules. |
| [3.5.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `shall` | Service provider; inbound PUT; for provided `readWrite`/`writeOnly` values | `crate` · operation | Replace the existing values. |
| [3.5.1-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `may` | Service provider; inbound PUT; for omitted `readWrite` attributes | `shared` · operation/adapter-contract | Treat them as not asserted. |
| [3.5.1-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `may` | Service provider; local PUT; for omitted `readWrite` attributes | `adapter` · adapter-contract | Clear existing values or assign defaults, considering client visibility/understanding if desired. |
| [3.5.1-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `shall` | Service provider; local PUT; once choosing treatment of an omitted `readWrite` attribute | `shared` · operation/adapter-contract | Produce either the removed or defaulted state; do not leave the omission semantically unresolved. |
| [3.5.1-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `may` | Client; outbound PUT; when overriding defaults/clearing | `crate` · serialization | Send `null` for a single-valued attribute or `[]` for a multi-valued attribute. |
| [3.5.1-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `must` | Service provider; inbound PUT; when immutable values already exist | `crate` · validation/operation | Require submitted values to match existing values. |
| [3.5.1-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `should` | Service provider; outbound PUT failure; when immutable submitted values mismatch | `shared` · operation/adapter-contract | Return HTTP 400 with `scimType: mutability`. |
| [3.5.1-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `shall` | Service provider; inbound PUT; when immutable attribute has no existing value | `crate` · operation | Apply the new value. |
| [3.5.1-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `shall` | Service provider; inbound PUT; when request contains `readOnly` values | `crate` · operation | Ignore them rather than reject or replace. |
| [3.5.1-12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `must` | Client; outbound PUT; for attributes marked required | `crate` · validation/serialization | Include each required attribute. |
| [3.5.1-13](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.1) | `unkeyed-normative` | Service provider; outbound PUT response; on success unless another rule applies | `shared` · operation/serialization/adapter-contract | Return HTTP 200 and the entire resulting resource. |
| [3.5.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `optional` | Service provider; capability activation; when PATCH support is selected | `shared` · configuration/adapter-contract | Implement the complete PatchOp contract and advertise actual support. |
| [3.5.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `unkeyed-normative` | PATCH parser/executor; inbound/local; always | `crate` · parse/validation | Do not support array indexing or RFC 6902 operations such as `move`; only SCIM operations are allowed. |
| [3.5.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` | PATCH producer/parser; wire/parse; for every request | `crate` · validation/serialization | Include `schemas` with the exact PatchOp message URI. |
| [3.5.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` | PATCH producer/parser; wire/parse; for every request | `crate` · validation/serialization | Include `Operations` as an array of one or more operations. |
| [3.5.2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` / `may` | PATCH producer/parser; wire/parse; for each operation | `crate` · validation | Include exactly one `op` member. The three RFC-defined values that may be selected are `add`, `remove`, and `replace`; this producer wording does not by itself create a consumer rejection rule for every unknown extension value. |
| [3.5.2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `optional` / `required` | PATCH producer/parser; wire/parse; by operation | `crate` · validation | Permit omitted `path` for add/replace; require it for remove. |
| [3.5.2-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `unkeyed-normative` | PATCH parser; inbound; when `path` exists | `crate` · parse | Conform to published Figure 7 `PATH = attrPath / valuePath [subAttr]`; EID 7122 is held and cannot silently add `attrExp`. |
| [3.5.2-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` | PATCH executor; local; for every attribute operation | `crate` · validation/operation | Enforce RFC 7643 schema and mutability compatibility. |
| [3.5.2-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must-not` | Client; outbound PATCH; for an already-valued `readOnly` or `immutable` attribute | `crate` · validation | Do not modify it. |
| [3.5.2-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `may` | Client/executor; PATCH; when immutable attribute is unassigned | `crate` · operation | Add its initial value. |
| [3.5.2-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | Service provider; outbound PATCH failure; when schema/mutability is incompatible | `shared` · operation/adapter-contract | Return the appropriate HTTP status and §3.12 SCIM Error. |
| [3.5.2-12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | PATCH executor; local; before operations unless explicitly changed | `crate` · operation | Assume the provider representation's current `schemas` value. |
| [3.5.2-13](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | PATCH executor; local; after an operation modifies `schemas` | `crate` · operation | Evaluate later operations against the modified schema set. |
| [3.5.2-14](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `may` | Client/executor; PATCH; when adding/replacing a fully qualified extension attribute | `crate` · operation | Implicitly add the extension URI to `schemas`. |
| [3.5.2-15](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `unkeyed-normative` | PATCH executor; local; for multiple operations | `crate` · operation | Apply sequentially in array order, feeding each resulting state to the next, and stop at first error. |
| [3.5.2-16](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | PATCH executor; local; when a multi-valued element's `primary` becomes true | `crate` · operation | Set every other element's `primary` to false. |
| [3.5.2-17](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | Service provider; PATCH operation; for every request | `shared` · operation/adapter-contract | Treat the entire request atomically. |
| [3.5.2-18](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` | Service provider; PATCH operation; when any operation fails | `adapter` · adapter-contract | Restore the original persisted resource. |
| [3.5.2-19](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `shall` | Service provider; outbound PATCH failure; when any operation fails | `shared` · operation/adapter-contract | Return a failure status and §3.12 JSON error. |
| [3.5.2-20](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` / `may` | Service provider; outbound PATCH success; when no `attributes` parameter is present | `shared` · operation/serialization/adapter-contract | Return either HTTP 200 plus the resulting resource or HTTP 204 plus appropriate headers. |
| [3.5.2-21](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2) | `must` | Service provider; outbound PATCH success; when `attributes` is specified | `shared` · operation/serialization/adapter-contract | Return HTTP 200 with the projected resulting resource. |
| [3.5.2.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `must` | PATCH producer/parser; wire/parse; for every add operation | `crate` · validation | Include `value`. |
| [3.5.2.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `may` | PATCH producer/parser; wire/parse; for add `value` | `crate` · parse/serialization | Represent it as an appropriate scalar or JSON object/array for the target. |
| [3.5.2.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `unkeyed-normative` | PATCH executor; local; when add path is omitted | `crate` · operation | Treat the resource as target and add each attribute supplied in `value`. |
| [3.5.2.1-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `unkeyed-normative` | PATCH executor; local; when target attribute has no value | `crate` · operation | Add the attribute and value. |
| [3.5.2.1-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `shall` | PATCH producer/executor; wire/local; when target is complex | `crate` · validation/operation | Supply a set of sub-attributes in `value`. |
| [3.5.2.1-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `unkeyed-normative` | PATCH executor; local; when target is multi-valued | `crate` · operation | Append a new value. |
| [3.5.2.1-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `unkeyed-normative` | PATCH executor; local; when target is single-valued/existing | `crate` · operation | Replace the existing value. |
| [3.5.2.1-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `should` | PATCH executor; local; when target already contains an equal value | `crate` · operation | Make no state change and return success. |
| [3.5.2.1-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.1) | `shall-not` | Service provider; local metadata; for a duplicate add with no other changes | `shared` · operation/adapter-contract | Do not change the resource modification timestamp. |
| [3.5.2.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `unkeyed-normative` | Service provider; outbound PATCH failure; when remove path is absent | `crate` · validation/operation | Return HTTP 400 with `scimType: noTarget`. |
| [3.5.2.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `shall` | PATCH executor; local; when removing a single-valued attribute | `crate` · operation | Remove it and consider it unassigned. |
| [3.5.2.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `shall` | PATCH executor; local; when removing an unfiltered multi-valued attribute | `crate` · operation | Remove all values and consider the attribute unassigned. |
| [3.5.2.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `shall` | PATCH executor; local; when a value filter removes the last multi-value | `crate` · operation | Consider the multi-valued attribute unassigned. |
| [3.5.2.2-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `shall` | PATCH executor; local; when filtered complex records/sub-attributes are removed | `crate` · operation | Consider removed sub-attributes unassigned and the parent unassigned if no records remain. |
| [3.5.2.2-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.2) | `shall` | Service provider; outbound PATCH failure; when removal makes a required/read-only attribute unassigned | `shared` · operation/adapter-contract | Return §3.12 error with `scimType: mutability`. |
| [3.5.2.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `shall` | PATCH producer/executor; wire/local; when replace path is absent | `crate` · validation/operation | Require `value` to contain one or more attributes and replace those attributes on the resource. |
| [3.5.2.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `unkeyed-normative` | PATCH executor; local; when target is single-valued or unfiltered multi-valued | `crate` · operation | Replace the target value or complete value list. |
| [3.5.2.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `shall` | PATCH executor; local; when target attribute does not exist | `crate` · operation | Treat replace as add. |
| [3.5.2.3-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `shall` | PATCH producer/executor; wire/local; when target is complex | `crate` · validation/operation | Supply sub-attributes, replace/add those supplied, and preserve unspecified sub-attributes. |
| [3.5.2.3-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `shall` | PATCH executor; local; when a valuePath matches multi-valued records | `crate` · operation | Replace all matching record values. |
| [3.5.2.3-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `unkeyed-normative` | PATCH executor; local; when a valuePath plus sub-attribute matches records | `crate` · operation | Replace that sub-attribute in every matching record. |
| [3.5.2.3-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2.3) | `shall` | Service provider; outbound PATCH failure; when supplied valuePath matches no record | `crate` · operation | Return HTTP 400 with `scimType: noTarget`. |
| [3.6-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `may` | Service provider; delete implementation; when retaining tombstoned data | `adapter` · adapter-contract | Use soft deletion. |
| [3.6-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `must` | Service provider; outbound response; for every later operation on a deleted resource | `adapter` · adapter-contract | Return HTTP 404. |
| [3.6-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `must` | Service provider; outbound query; after deletion | `adapter` · adapter-contract | Omit the resource from query results. |
| [3.6-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `should-not` | Service provider; uniqueness processing; after deletion | `adapter` · adapter-contract | Treat deleted data as a conflict. |
| [3.6-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `should-not` | Service provider; outbound create response; when recreating a formerly deleted unique value | `adapter` · adapter-contract | Fail with 409 solely because of the deleted resource. |
| [3.6-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.6) | `shall` | Service provider; outbound delete response; on success | `adapter` · adapter-contract | Return HTTP 204 No Content. |

### Sections 3.7–3.7.4: Bulk

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [3.7-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `optional` | Service provider; capability activation; when Bulk support is selected | `shared` · configuration/adapter-contract | Implement the complete BulkRequest/BulkResponse processing contract and advertise truthful limits/support. |
| [3.7-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `unkeyed-normative` | Bulk producer/parser; wire/parse; for requests/responses | `crate` · validation/serialization | Use the exact BulkRequest and BulkResponse schema URIs. |
| [3.7-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `optional` | Client/parser; wire/parse; request only | `crate` · validation | Permit integer `failOnErrors`; prohibit it in responses. The RFC does not state how a negative value is processed. |
| [3.7-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; wire/parse; always | `crate` · validation | Include multi-valued `Operations`. |
| [3.7-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; wire/parse; each operation | `crate` · validation | Include `method` and constrain it to POST, PUT, PATCH, or DELETE. |
| [3.7-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; wire/parse; when method is POST | `crate` · validation | Include client-created `bulkId` unique within the request. |
| [3.7-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `may` | Bulk producer/parser; wire/parse; when ETags are supported and method is PUT/PATCH/DELETE | `crate` · validation/serialization | Include `version`. |
| [3.7-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; inbound request; every operation | `crate` · validation | Include relative `path`; POST targets a resource-type endpoint, all other methods target a specific resource. |
| [3.7-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; inbound request; method POST/PUT/PATCH | `crate` · validation | Include `data` shaped exactly as the corresponding standalone operation body. |
| [3.7-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `required` | Bulk producer/parser; outbound response; every operation except failed POST | `crate` · validation/serialization | Include resource endpoint `location`. |
| [3.7-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Bulk response producer; outbound; for a non-2xx operation | `crate` · validation/serialization | Include `response` with the operation's HTTP response body. |
| [3.7-12](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `may` | Bulk response producer; outbound; for normal 2xx completion | `crate` · serialization | Omit `response`. |
| [3.7-13](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Bulk response producer; outbound; for an error result | `crate` · validation/serialization | Make `response` a §3.12 detail error consistent with the per-operation `status`. |
| [3.7-14](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Service provider; outbound Bulk response; when the Bulk job itself is accepted/processed successfully | `adapter` · adapter-contract | Return HTTP 200; otherwise return an appropriate top-level HTTP error. |
| [3.7-15](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Bulk executor; local; absent a reached `failOnErrors` threshold | `adapter` · adapter-contract | Continue as many operations as possible despite partial failures. |
| [3.7-16](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `may` | Client/Bulk executor; request/local; when client sets `failOnErrors` | `shared` · operation/adapter-contract | Stop remaining operations after the requested number of errors and return processed results. |
| [3.7-17](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `may` | Client; outbound Bulk POST operation; when later operations need the new resource | `crate` · serialization | Supply a `bulkId`. |
| [3.7-18](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Service provider; outbound Bulk response; when POST supplied `bulkId` | `crate` · validation/serialization | Echo the same `bulkId` with the created resource result. |
| [3.7-19](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `may` | Service provider; local Bulk execution; when optimizing order | `adapter` · adapter-contract | Reorder operations only under the next invariant. |
| [3.7-20](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7) | `must` | Service provider; local Bulk execution; when reordering | `adapter` · adapter-contract | Preserve client intent and the same stateful result as non-optimized processing. |
| [3.7.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.1) | `must` | Bulk executor; local; when circular cross-references exist in one job | `adapter` · adapter-contract | Attempt to resolve them. |
| [3.7.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.1) | `may` | Service provider; outbound Bulk result; after one failed circular-resolution attempt | `adapter` · adapter-contract | Stop trying and return HTTP 409. |
| [3.7.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.2) | `unkeyed-normative` | Client/parser; wire/parse; for a cross-reference to a new resource | `crate` · validation/serialization | Encode it as literal `bulkId:` followed by that operation's surrogate ID. |
| [3.7.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.2) | `must` | Service provider; local Bulk execution; after referenced resource creation | `adapter` · adapter-contract | Replace every matching `bulkId:<id>` reference with the permanent resource ID. |
| [3.7.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.2) | `must` | Service provider; local Bulk execution; when extensions contain resource references | `adapter` · adapter-contract | Apply the same bulkId resolution, not only core-schema references. |
| [3.7.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.3) | `must` | Bulk response producer; outbound; always | `crate` · validation/serialization | Include results for all processed operations. |
| [3.7.3-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.3) | `must` | Bulk response producer; outbound; each result except failed POST | `crate` · validation/serialization | Include endpoint `location`. |
| [3.7.3-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.3) | `must` | Bulk response producer; outbound; each result | `crate` · validation/serialization | Include the standalone HTTP status code. |
| [3.7.3-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.3) | `must` | Bulk response producer; outbound; on an operation error | `crate` · validation/serialization | Include a human-readable explanation; reconcile this prose with §3.7's required `response` Error object and verified EID 7916. |
| [3.7.4-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.4) | `must` | Service provider; capability configuration; when Bulk is supported | `shared` · configuration/adapter-contract | Define maximum operation count and raw payload size. |
| [3.7.4-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.4) | `may` | Service provider; discovery; when publishing Bulk limits | `shared` · serialization/adapter-contract | Expose them in ServiceProviderConfig. |
| [3.7.4-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.4) | `must` | Service provider; outbound Bulk failure; when either configured limit is exceeded | `shared` · operation/adapter-contract | Return HTTP 413. |
| [3.7.4-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.4) | `must` | Service provider; outbound Bulk failure; on HTTP 413 | `shared` · serialization/adapter-contract | Identify the exceeded limit in the SCIM error body. |

### Sections 3.8–3.14: media, projection, notation, `/Me`, errors, protocol versioning, and ETags

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [3.8-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `must` | Server; inbound/outbound wire; always | `shared` · parse/serialization/adapter-contract | Accept requests and produce JSON-structured responses encoded as UTF-8. |
| [3.8-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `shall` | Client/server; wire; when no alternate encoding is negotiated | `shared` · parse/serialization/adapter-contract | Use UTF-8 as default. |
| [3.8-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `may` | Service provider; capability activation; when adding media types | `adapter` · adapter-contract | Support media types beyond SCIM JSON without weakening the required type. |
| [3.8-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `must` | Client; outbound request; when using a non-default encoding | `adapter` · adapter-contract | Declare the submitted format in `Content-Type` per RFC 7231. |
| [3.8-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `may` | Client; outbound request; when negotiating response format | `adapter` · adapter-contract | Use `Accept` or a supported URI suffix. |
| [3.8-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `must` | Service provider; content negotiation; always | `adapter` · adapter-contract | Support `Accept: application/scim+json`. |
| [3.8-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `should` | Service provider; content negotiation; by default | `adapter` · adapter-contract | Also support `Accept: application/json`. |
| [3.8-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `unkeyed-normative` | Service provider; outbound representation; when no format is specified | `adapter` · adapter-contract | Default to `application/scim+json`. |
| [3.8-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8) | `unkeyed-normative` | Resource/message producer/parser; wire; always | `crate` · parse/serialization | Encode singular attributes as JSON name/value pairs, multi-valued attributes as arrays, and complex values as objects. |
| [3.9-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `unkeyed-normative` | Service provider; outbound resource; absent projection parameters | `crate` · operation | Return the `always` minimum set plus the `default` set. |
| [3.9-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `may` | Client; outbound operation; when any operation returns a resource | `crate` · serialization | Request a partial representation using exactly one of the mutually exclusive `attributes` or `excludedAttributes` parameters. |
| [3.9-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `shall` | Service provider; outbound projection; when `attributes` is supplied | `crate` · operation | Override the default set. |
| [3.9-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `must` | Service provider; outbound projection; when `attributes` is supplied | `crate` · operation | Include all `always` attributes plus every explicitly requested attribute/sub-attribute. |
| [3.9-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `must` | Service provider; outbound projection; when `excludedAttributes` is supplied | `crate` · operation | Include all `always` attributes and the `default` set minus requested exclusions. |
| [3.9-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) | `unkeyed-normative` | Parser; inbound; for either projection parameter | `crate` · parse/validation | Parse a comma-separated list of standard attribute paths. |
| [3.10-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.10) | `unkeyed-normative` | Path producer/parser/resolver; wire/local; all operations | `crate` · parse/validation | Identify an attribute as optional schema URN plus `:` plus attribute name, with dotted sub-attribute notation for complex attributes. |
| [3.10-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.10) | `may` | Client; outbound path; when referencing a core-schema attribute | `crate` · serialization | Omit the core schema URN prefix. |
| [3.10-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.10) | `should` | Client; outbound path; when referencing an extension attribute | `crate` · serialization | Fully qualify it with its extension schema URN to prevent collisions. |
| [3.10-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.10) | `unkeyed-normative` | Path parser/resolver; parse/local; always | `crate` · parse/operation | Compare schema URN, attribute name, and sub-attribute name case-insensitively. |
| [3.11-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `may` | Client/service provider; capability activation; for the authenticated subject alias | `shared` · configuration/adapter-contract | Use `<base-URI>/Me` for any SCIM operation. |
| [3.11-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `should` | Service provider; outbound response; when `/Me` is unsupported | `adapter` · adapter-contract | Return HTTP 501. |
| [3.11-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `may` | Service provider; outbound response; when `/Me` resolves | `adapter` · adapter-contract | Return HTTP 308 to the permanent resource; the client may repeat there. |
| [3.11-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `may` | Service provider; inbound operation; when `/Me` resolves | `adapter` · adapter-contract | Process the request directly. |
| [3.11-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `must` | Service provider; outbound direct `/Me` response | `adapter` · adapter-contract | Set `Location` to the aliased resource's permanent location. |
| [3.11-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11) | `unkeyed-normative` | Service provider; inbound `/Me` POST; when creating | `adapter` · adapter-contract | Choose the resource type from authenticated-subject context and request attributes; apply §7.6 for anonymous use. |
| [3.12-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `must` | Implementer/service provider; outbound failure; whenever returning an operation error | `shared` · serialization/adapter-contract | Return a JSON SCIM Error body in addition to the HTTP status. |
| [3.12-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `unkeyed-normative` | Error producer/parser; wire; always | `crate` · validation/serialization | Identify the body with the Error schema URI. |
| [3.12-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `required` | Error producer/parser; wire; always | `crate` · validation/serialization | Include `status` as a JSON string matching the HTTP status. |
| [3.12-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `optional` | Error producer/parser; wire; when more detail is available | `crate` · validation/serialization | Include registered `scimType` and human-readable `detail`. |
| [3.12-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `should` | Client/service provider; inbound/outbound; for statuses in Table 8 | `shared` · operation/adapter-contract | Handle each status according to its method applicability and stated meaning. |
| [3.12-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `should-not` | Client; inbound 307; when following temporary redirect | `adapter` · adapter-contract | Treat redirected location as permanent; continue using original URI. |
| [3.12-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `should` | Client; inbound 308; when following permanent redirect | `adapter` · adapter-contract | Adopt redirected location as permanent reference. |
| [3.12-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `should` | Service provider; outbound 500; when safe to disclose | `adapter` · adapter-contract | Provide descriptive debugging advice without violating security/privacy. |
| [3.12-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `unkeyed-normative` | Error producer/parser; wire; on applicable 400 failures | `crate` · validation/serialization | Use Table 9 meanings/applicability for `invalidFilter`, `tooMany`, `uniqueness`, `mutability`, `invalidSyntax`, `invalidPath`, `noTarget`, `invalidValue`, `invalidVers`, and `sensitive`. |
| [3.12-10](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `shall-not` | Client; outbound URI; when data is personal/sensitive | `shared` · validation/adapter-contract | Do not transmit that information in request URIs; §7.5.2 defines the operational policy. |
| [3.12-11](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12) | `may` | Bulk executor; per-operation error; when Table 9 applicability fits | `crate` · operation | Use the same detail error types within Bulk. |
| [3.13-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.13) | `may` | Client/adapter; outbound target; when selecting a protocol version | `shared` · serialization/adapter-contract | Append a version path segment. |
| [3.13-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.13) | `must` | Client/parser; wire/parse; when version is present | `shared` · parse/adapter-contract | Place `v<number>` immediately before the resource endpoint. |
| [3.13-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.13) | `must` | Service provider; inbound dispatch; when version is present | `adapter` · adapter-contract | Execute that protocol version or reject the request. |
| [3.13-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.13) | `should` | Service provider; inbound dispatch; when version is omitted | `adapter` · adapter-contract | Use the most recent supported SCIM version. |
| [3.14-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | `may` | Service provider; capability activation; when resource versioning is selected | `shared` · configuration/adapter-contract | Support weak ETags for conditional retrieval/update. |
| [3.14-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | `must` | Service provider; outbound resource response; when ETags are supported | `adapter` · adapter-contract | Put the SCIM ETag in the HTTP `ETag` header. |
| [3.14-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | `should` | Service provider; outbound resource representation; when ETags are supported | `shared` · serialization/adapter-contract | Mirror it in `meta.version`. |
| [3.14-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | `may` | Client; outbound retrieval; when an ETag is known | `adapter` · adapter-contract | Use RFC 7232 `If-None-Match`; an unchanged resource yields 304 with empty body. |
| [3.14-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.14) | `may` | Client; outbound PUT/PATCH; when provider versioning is supported | `adapter` · adapter-contract | Use RFC 7232 `If-Match` so mutation succeeds only for the latest matching version. |

### Sections 4–6.2: discovery, international strings, and tenancy

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [4-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `may` | Client/service provider; discovery; when retrieving provider capabilities | `shared` · adapter-contract | GET the three discovery endpoints. |
| [4-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `shall` | Service provider; outbound `/ServiceProviderConfig`; always | `shared` · validation/serialization/adapter-contract | Return the RFC 7643 ServiceProviderConfig JSON object with its exact schema URI and truthful capabilities. |
| [4-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `shall` | Service provider; outbound collection `/Schemas`; always | `shared` · operation/serialization/adapter-contract | Return every supported schema in ListResponse form. |
| [4-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `unkeyed-normative` | Service provider; outbound item `/Schemas/{schema-uri}`; when a specific schema is requested | `shared` · operation/serialization/adapter-contract | Return that RFC 7643 Schema object using the schema URI as identifier. |
| [4-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `unkeyed-normative` | Service provider; outbound `/ResourceTypes`; always | `shared` · operation/serialization/adapter-contract | Describe each available resource type's singular endpoint, core schema URI, and supported extensions. Verified EID 8365 corrects only “endpoints” to “endpoint”. |
| [4-06](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `unkeyed-normative` | Service provider; outbound specific discovery item; when one ResourceType/Schema is requested | `shared` · operation/serialization/adapter-contract | Return one JSON object as for a known resource. |
| [4-07](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `shall` | Service provider; outbound collection discovery; when multiple ResourceTypes/Schemas are returned | `crate` · serialization | Use ListResponse. |
| [4-08](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `shall` | Service provider; inbound discovery query; when filtering/sorting/pagination parameters are supplied | `shared` · operation/adapter-contract | Ignore them. |
| [4-09](https://www.rfc-editor.org/rfc/rfc7644.html#section-4) | `should` | Service provider; outbound discovery response; when `filter` is supplied | `adapter` · adapter-contract | Return HTTP 403 so clients cannot infer that filter conditions were evaluated. |
| [5-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-5) | `must` | Service provider; local comparison; before comparing or testing uniqueness of `userName`/`password` | `shared` · validation/operation/adapter-contract | Apply RFC 7613 §§3–4 preparation, enforcement, and comparison rules, including its username case-mapping guidance. |
| [6-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-6) | `optional` | Service provider; deployment capability; when partitioning resources by tenants | `deployment` · documentation | Choose and document a tenancy scheme; RFC 7644 supplies no protocol scheme. |
| [6.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-6.1) | `may` | Service provider; local tenant resolution; when tenancy is enabled | `deployment` · adapter-contract | Infer tenant from authentication. |
| [6.1-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-6.1) | `may` | Service provider; inbound tenant selection; when a client can address multiple tenants | `deployment` · adapter-contract | Use a URL prefix, subdomain, or HTTP header. |
| [6.1-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-6.1) | `unkeyed-normative` | Service provider; authorization; when explicit tenant selection exists | `deployment` · adapter-contract/documentation | Enforce cross-tenant access control and define precedence versus implicit association; this is lowercase security guidance, not BCP 14 `SHOULD`. |
| [6.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-6.2) | `unkeyed-normative` | Service provider; identifier policy; in multi-tenant deployments | `deployment` · adapter-contract | Global ID uniqueness is optional; scope client-defined `externalId` uniqueness to the associated tenant. |

### Sections 7–8.2: security, privacy, and registrations

| Candidate / source | Level | Actor; direction; condition | Owner · enforcement | Required outcome |
|---|---|---|---|---|
| [7.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.1) | `must-not` | SCIM client; outbound URI; whenever generating an HTTP URI reference | `shared` · validation/adapter-contract | Do not generate a `userinfo` component or its `@` delimiter. |
| [7.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.2) | `must` | SCIM client and service provider; transport; for all SCIM communication | `deployment` · documentation | Require a transport-layer security mechanism. |
| [7.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.2) | `must` | Service provider; transport capability; always | `deployment` · documentation | Support the exact TLS 1.2 baseline named by RFC 5246. |
| [7.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.2) | `may` | Service provider; transport capability; when adding mechanisms | `deployment` · documentation | Support additional mechanisms meeting local security requirements. |
| [7.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.2) | `must` | Client; transport validation; when TLS is used | `deployment` · documentation | Perform server identity checking under RFC 6125. |
| [7.3-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.3) | `must` | Implementer; authorization security; when authorization tokens are used | `deployment` · documentation | Account for RFC 7521 §8 threats and countermeasures. |
| [7.4-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.4) | `must` | Token/cookie issuer; security; whenever bearer tokens/cookies authorize access | `deployment` · documentation | Provide enough entropy to resist guessing. |
| [7.4-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.4) | `must` | Client/service provider; transport; when exchanging bearer tokens/cookies | `deployment` · documentation | Use TLS. |
| [7.4-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.4) | `must` | Token issuer/service provider; token lifecycle; for bearer tokens | `deployment` · documentation | Give each a limited lifetime discoverable directly or indirectly by the provider. |
| [7.4-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.4) | `should` | Cookie issuer/service provider; cookie lifecycle; for authentication cookies | `deployment` · documentation | Limit lifetime to no longer than a browser session. |
| [7.4-05](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.4) | `unkeyed-normative` | Cookie issuer/service provider; cookie lifecycle; when setting a cookie | `deployment` · documentation | Set an expiry limiting session-cookie lifetime; the source uses lowercase `should`. |
| [7.5.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.1) | `must` | Implementer/deployment; privacy; whenever processing RFC 7643 personal data | `shared` · documentation/adapter-contract | Apply RFC 7643's privacy considerations. |
| [7.5.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2) | `should` | Client; outbound GET query; before placing filters in a URI | `adapter` · adapter-contract | Evaluate whether filter contents leak sensitive/confidential information through URIs/logs. |
| [7.5.2-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2) | `should` | Client; outbound query; when a filter carries sensitive/confidential data | `adapter` · adapter-contract | Use POST `/.search` instead of GET. |
| [7.5.2-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2) | `should` | Service provider; outbound response; when GET filter contains sensitive/confidential personal data | `shared` · operation/adapter-contract | Return HTTP 403. |
| [7.5.2-04](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2) | `may` | Service provider; outbound 403; in the sensitive-filter case | `crate` · serialization | Include `scimType: sensitive`. Verified EID 6893 makes the example body status `403`. |
| [7.6-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.6) | `unkeyed-normative` | Service provider/deployment; security; when anonymous requests are accepted | `deployment` · documentation/adapter-contract | Put appropriate anti-abuse controls in place; the source's lowercase `should` is not BCP 14 but expresses the security boundary. |
| [7.6-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.6) | `may` | Deployment; security; when choosing anonymous-request controls | `deployment` · documentation | Use UI-client authentication/CAPTCHA, request limits, and/or inactive-by-default plus secondary confirmation. |
| [7.7-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.7) | `should` | Administrator; storage security; when storing credentials | `deployment` · documentation | Follow RFC 6819 §5.1.4.1 recommendations, including input validation and non-cleartext protected storage. |
| [7.7-02](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.7) | `should` | Administrator; online-secret security; when exposing authentication | `deployment` · documentation | Apply RFC 6819 §5.1.4.2 countermeasures such as password policy, lockout/tarpitting, and extra factors. |
| [7.7-03](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.7) | `should` | Service provider; authorization design; always | `deployment` · adapter-contract/documentation | Define an access-control model separating client applications' needs and user self-service rights. |
| [7.8-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.8) | `must` | Comparator; local; before Unicode filter comparison or username/password uniqueness checks | `crate` · validation/operation | Prepare strings appropriately under §5. |
| [8.1-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-8.1) | `should` | Application/client; outbound content; when using SCIM | `shared` · serialization/adapter-contract | Use `application/scim+json`. |
| [8.2-01](https://www.rfc-editor.org/rfc/rfc7644.html#section-8.2) | `unkeyed-normative` | Message producer/parser/registry; wire/local; for RFC 7644 messages | `crate` · validation/serialization | Bind the six registered URIs to ListResponse, SearchRequest, PatchOp, BulkRequest, BulkResponse, and Error exactly as Table 10 defines. |

The Abstract, Status of This Memo, Copyright Notice, and table of contents are
metadata/legal material.  Sections 1 and 1.1 provide scope/audience context
captured in the definitions table but no independent operation; Sections 3,
7, 7.5, 8, and 9 are containers with no additional rule beyond their
subsections.  Acknowledgements, Contributors, and Authors' Addresses contain no
implementation obligations.  Section 9.1 is represented by the
incorporated-reference table above; Section 9.2 is source metadata rather than
imported conformance.

## Optional capability activation rules

An optional capability is not a free-standing boolean.  Selecting it activates
the complete dependent rule set shown here.

| Capability | Activation signal | Mandatory/recommended rules activated | Boundary |
|---|---|---|---|
| Filtering | Provider accepts `filter` and advertises `filter.supported` | §3.4.2.2 grammar, case-insensitive names/operators, schema-aware typed evaluation, result restriction, invalidFilter outcomes, `caseExact`, §5/§7.8 Unicode treatment; complex bracket filters are a further nested option. | Parser/evaluator `crate`; dataset and HTTP outcome `shared`. |
| Sorting | Provider accepts `sortBy`/`sortOrder` and advertises sort | §3.4.2.3 selection, primary/first multi-value, missing-value placement, default ascending, Unicode ordering by type/`caseExact`; RFC 9865 adds cursor continuity when cursor mode is separately selected. | Sort primitive `crate`; query execution `shared`. |
| Index pagination | Base RFC query uses `startIndex`/`count` or provider defaults to index | §3.4.2 ListResponse cardinality plus §3.4.2.4 normalization, count cap, metadata, and stateless-client warning. | DTO/normalization `crate`; result window `adapter`. |
| Cursor pagination (RFC 9865 update) | Request uses `cursor`, provider emits `nextCursor`, or cursor is the advertised/default method | RFC 9865 §§2–5: opaque URL-safe cursors, same-query continuity, next/previous rules, new errors, optional totalResults omission, POST search members, truthful discovery, authorization continuity, and cursor security. | Out of this map's implementation destination, but the RFC 7644 record must link the update and base APIs must not make it impossible. |
| PATCH | Provider advertises PATCH and accepts PatchOp | All §3.5.2 shape/path/mutability/sequential/atomic/error/success rules and add/remove/replace semantics. The adapter must provide transactional restore. | `shared`. |
| Bulk | Provider advertises Bulk and exposes limits | All §3.7 schema/cardinality/execution/dependency/result/limit rules; supporting PATCH inside Bulk additionally activates PATCH. | `shared`; execution/persistence `adapter`. |
| `/Me` | Provider resolves `/Me` for an authenticated or allowed anonymous subject | §3.11 response choice, permanent Location, resource-type decision for POST, plus authentication/authorization and anonymous controls. | Mostly `adapter`/`deployment`. |
| Protocol version path | A request contains `v<number>` | Exact segment syntax and execute-or-reject; absent version defaults to newest supported by recommendation. | `adapter`. |
| ETags | Provider exposes resource versioning | RFC 7232 syntax/conditions, HTTP `ETag`, recommended `meta.version`, atomic conditional mutations; Bulk `version` becomes usable. | Syntax/decision types `crate`; persisted concurrency `adapter`. |
| Anonymous requests | Deployment permits them | §7.6 anti-abuse boundary, least privilege, transport/privacy, plus operation-specific validation. | `deployment`/`adapter`. |
| Multi-tenancy | Deployment partitions resources | Explicit/inferred tenant resolution, cross-tenant authorization, tenant-scoped `externalId`, and documented precedence. | `deployment`/`adapter`. |
| Alternative media/encoding | Provider accepts anything beyond UTF-8 SCIM JSON | Required UTF-8 and `application/scim+json` support remain; Content-Type/Accept negotiation becomes adapter-owned. | `adapter`. |
| Asynchronous SCIM requests (RFC 9967 update) | Provider honors `Prefer: respond-async` or advertises a non-`none` async mode | RFC 9967 §§2.5.1, 3, and 4: 202/no body, `Set-Txn`, `Preference-Applied`, constrained `Location`, completion events, per-Bulk-operation correlation, and discovery. | Out of this map's implementation destination; record relationship only unless scope is redrawn. |

## Errata reconciliation

The official catalog contains exactly 18 entries as of the audit date.  The
local treatment below follows `docs/rfcs/README.md`: verified errata may amend
the baseline; held entries are document-update compatibility inputs; reported
entries remain hypotheses.  There are no rejected RFC 7644 errata currently.

| Erratum | Upstream status | Affected source | Local treatment and effect |
|---|---|---|---|
| [EID 6893](https://www.rfc-editor.org/errata/eid6893) | Verified, editorial | §7.5.2 | Base: the non-normative sensitive-filter example body status is `403`, matching the HTTP line and normative recommendation. |
| [EID 7898](https://www.rfc-editor.org/errata/eid7898) | Verified, editorial | §3.12 | Base: add the missing JSON comma after `scimType: mutability`; no semantic requirement changes. |
| [EID 7916](https://www.rfc-editor.org/errata/eid7916) | Verified, technical | §3.7.3 | Base: remove the stray success status and correct the failed-operation JSON example. It reinforces that an error result carries SCIM error fields, but does not erase §3.7's required `response` contract. |
| [EID 8096](https://www.rfc-editor.org/errata/eid8096) | Verified, technical | §3.5.2.1 | Base: add the missing closing brace in the add-without-path example; processing semantics are unchanged. |
| [EID 8365](https://www.rfc-editor.org/errata/eid8365) | Verified, technical | §4 | Base: each ResourceType defines one singular `endpoint`, consistent with RFC 7643 §6. |
| [EID 4978](https://www.rfc-editor.org/errata/eid4978) | Reported, technical | §4 | Reported hypothesis only; do **not** pluralize `/ServiceProviderConfig`. Published RFC 7644 and RFC 7643 use the singular endpoint. |
| [EID 5050](https://www.rfc-editor.org/errata/eid5050) | Reported, technical | §3.7.3 | Reported hypothesis: the Bulk PATCH `data` example omits the PatchOp envelope. Do not treat it as published text, but standalone §3.7 already requires `data` to match a normal PATCH body. |
| [EID 5295](https://www.rfc-editor.org/errata/eid5295) | Reported, technical | §3.5.2.1 | Reported hypothesis about response-only `Authorization`/`Location` headers and ambiguity of 204 after a real add. Base success alternatives remain §3.5.2. |
| [EID 6010](https://www.rfc-editor.org/errata/eid6010) | Reported, technical | §4 | Reported hypothesis correcting non-normative Figure 9 `itemsPerPage` from 10 to 2; no discovery rule changes. |
| [EID 7319](https://www.rfc-editor.org/errata/eid7319) | Reported, technical | §3.4.2.2 | Reported whitespace proposal for `not (`. Published ABNF remains normative; decide compatibility explicitly. |
| [EID 7322](https://www.rfc-editor.org/errata/eid7322) | Reported, technical | §3.4.2.2 | Reported recursive `valLogExp` alternative to held EID 4690; hypothesis only. |
| [EID 8057](https://www.rfc-editor.org/errata/eid8057) | Reported, technical | §3.4.2.2 | Reported removal of inaccurate prose about hypothetical filter attributes; examples are non-authoritative and no behavior changes. |
| [EID 4670](https://www.rfc-editor.org/errata/eid4670) | Held for document update, technical | §3.4.2.2 | Document-update compatibility: proposes grouping, then attribute, then logical precedence. Published precedence remains the base claim; a named compatibility/parser decision is required before implementation. |
| [EID 4690](https://www.rfc-editor.org/errata/eid4690) | Held for document update, technical | §3.4.2.2 | Document-update compatibility: introduces non-recursive `valLogExp` to prevent nested valuePath recursion. Keep distinct from reported EID 7322. |
| [EID 7122](https://www.rfc-editor.org/errata/eid7122) | Held for document update, technical | §3.5.2 | Document-update compatibility: proposes adding `attrExp` to PATCH PATH for filtering primitive multi-valued attributes; not part of published Figure 7. |
| [EID 8084](https://www.rfc-editor.org/errata/eid8084) | Held for document update, technical | §3.4.3 | Document-update compatibility: adds missing resource `schemas` arrays to the POST-search response example, consistent with RFC 7643 §3. |
| [EID 8097](https://www.rfc-editor.org/errata/eid8097) | Held for document update, technical | §3.5.2.1 | Document-update compatibility: records ambiguity for add to a filtered path with no matched record; it supplies no replacement text. |
| [EID 8367](https://www.rfc-editor.org/errata/eid8367) | Held for document update, technical | §3.4.1 | Document-update compatibility: clarifies `{id}` should be the resource's `id` value, not merely an example of a resource identifier. |

## Standards-track update reconciliation

### RFC 9865

[RFC 9865 §1](https://www.rfc-editor.org/rfc/rfc9865.html#section-1)
states that it updates RFC 7644 by adding attributes to existing query and
response structures when `cursor` is used.  It does not repeal index
pagination.  The direct relationships are:

- `refines` RFC 7644 §§3.4.2 and 3.4.2.4 with `cursor`, `nextCursor`,
  `previousCursor`, cursor-specific count and totalResults behavior;
- `refines` §3.4.2.3 by requiring sort continuity when sort plus cursor mode is
  used;
- `refines` §3.4.3 by allowing the cursor members in SearchRequest;
- `refines` §3.12 with `invalidCursor`, `expiredCursor`, and `invalidCount`;
- `refines` §4 with pagination discovery.

Cursor support is optional.  Therefore the RFC 7644 completion route may leave
the RFC 9865 implementation outside this map, but the canonical RFC 7644 record
must list the update and must not claim that base index pagination excludes or
supersedes cursor mode.  If cursor support is activated later, every RFC 9865
mandatory rule becomes part of the supported profile.

### RFC 9967

[RFC 9967 §1](https://www.rfc-editor.org/rfc/rfc9967.html#section-1)
states that it updates RFC 7644 with optional asynchronous SCIM requests.  The
direct RFC 7644 relationships are:

- `refines` normal POST/PUT/PATCH/DELETE response behavior with
  `Prefer: respond-async`, HTTP 202, no body, `Set-Txn`,
  `Preference-Applied`, and constrained `Location` in
  [§2.5.1.1](https://www.rfc-editor.org/rfc/rfc9967.html#section-2.5.1.1);
- `refines` Bulk with one completion event per operation and stable original
  operation indices in
  [§2.5.1.2](https://www.rfc-editor.org/rfc/rfc9967.html#section-2.5.1.2);
- `reuses` RFC 7644 Bulk operation results and SCIM Error bodies in
  [§2.5.1.3](https://www.rfc-editor.org/rfc/rfc9967.html#section-2.5.1.3);
- `refines` discovery with `securityEvents.asyncRequest` in
  [§4](https://www.rfc-editor.org/rfc/rfc9967.html#section-4).

Asynchronous support is optional and RFC 9967 implementation is outside this
map.  The RFC 7644 inventory still needs update-source entries and relationship
links so that synchronous outcome types do not falsely claim to exhaust every
updated response mode.

## Cross-RFC relationship map

| RFC 7644 area | Relationship | Exact target | Effect |
|---|---|---|---|
| §§1, 3.1–3.7, 3.9–3.10, 4–5, 7.5, 7.8 | `depends-on` | [RFC 7643](https://www.rfc-editor.org/rfc/rfc7643.html) | Resource/schema identity, attributes, `schemas`, metadata, mutability, returned, required, `caseExact`, primary, discovery types, and privacy are prerequisites. RFC 7644 must consume one shared registry/resolver/lifecycle model. |
| §3.4.2.4 | `refined-by` | [RFC 9865 §2](https://www.rfc-editor.org/rfc/rfc9865.html#section-2) | Adds optional cursor pagination without removing index pagination. |
| §§3.3, 3.5–3.7, 3.12, 4 | `refined-by` | [RFC 9967 §2.5.1](https://www.rfc-editor.org/rfc/rfc9967.html#section-2.5.1) | Adds optional asynchronous request/outcome behavior. |
| All protocol concepts/security goals | `related` | [RFC 7642](https://www.rfc-editor.org/rfc/rfc7642.html) | Informational concepts and requirements context; RFC 7642 does not replace RFC 7644's protocol rules. |
| New resource types such as Device/EndpointApp | `implemented-by-consumer` | [RFC 9944](https://www.rfc-editor.org/rfc/rfc9944.html) | Extensions consume RFC 7644 endpoints, CRUD, query, PATCH, Bulk, projection, error, and ETag contracts; they do not alter the base baseline here. |

## Decisions and uncertainties that require later tickets or human review

1. **Filter grammar compatibility.** Published Figure 1 conflicts with examples
   and held EIDs 4670/4690; reported EIDs 7319/7322 propose further incompatible
   choices.  A later decision must define a conforming published grammar and
   separately named compatibility acceptance, without calling reported text
   normative.
2. **PATCH PATH primitive-value filtering.** Held EID 7122 proposes `attrExp`
   in PATH, while the published grammar excludes it.  Decide whether to expose
   only the base grammar or an explicit document-update compatibility mode.
3. **PATCH add with unmatched valuePath.** Held EID 8097 contains no corrected
   rule.  The implementation must not invent Azure-style synthesis and label it
   RFC behavior; any support needs an explicit policy.
4. **Unknown PATCH operation values.** §3.5.2 requires exactly one `op` but says
   its value *MAY* be one of the three standard operations.  Decide whether and
   how extension values are accepted; do not turn a producer statement into an
   undocumented universal consumer rejection rule.
5. **PATCH remove with no match.** §3.5.2.2's group-member prose recommends a
   no-op success, while Table 9 defines `noTarget` when a filtered path yields
   no match and §3.5.2.3 requires it for replace.  Resolve the operation-specific
   interpretation and record it explicitly.
6. **Bulk error shape.** §3.7 requires an error `response`; §3.7.3 speaks of a
   `status` description sub-attribute; verified EID 7916 repairs but does not
   fully reconcile the prose/example model.  Define one typed response model
   that preserves all non-conflicting mandatory data and document the remaining
   ambiguity.
7. **Negative `failOnErrors`.** §3.7 calls the field an integer and defines it
   as a number of accepted errors, but it does not explicitly prohibit or
   normalize negatives. A typed non-negative API may be a project invariant,
   but must not be mislabeled as an RFC rejection requirement.
8. **Both projection parameters present.** §3.9 calls `attributes` and
   `excludedAttributes` mutually exclusive but defines no required error.
   Reject only under a documented project/API invariant or an independently
   applicable invalid-value rule, not by inventing an RFC MUST.
9. **Resource identifier in path.** The published §3.4.1 says the resource
   identifier is “for example” `id`; held EID 8367 narrows it to `id`.  Base and
   compatibility treatment must be recorded before route/path contracts are
   frozen.
10. **`/Me` Location scope.** Confirm whether §3.11's “In any response” attaches
   only to direct processing or also to a 308 response; the HTTP redirect
   contract already needs a location, but its permanence semantics differ.
11. **PUT omitted `readWrite` values.** RFC 7644 deliberately allows clear or
   default and permits client-visibility considerations.  A friendly API needs
   a typed policy/adapter decision, not a generic strictness boolean.
12. **Sensitive-filter classification.** RFC 7644 recommends POST/403 but does
    not define which schema attributes are sensitive.  The crate can expose a
    registry-aware classifier hook; the deployment owns policy.
13. **PRECIS ownership and exact profiles.** RFC 7644 §5 imports RFC 7613 §§3–4
    for both `userName` and `password`.  The implementation plan must distinguish
    preparation/validation/comparison from storage and authorization and verify
    the exact profile behavior rather than substitute Unicode lowercasing.
14. **Optional updates scope.** RFC 9865 and RFC 9967 are formal updates but are
    outside this map's implementation destination.  Human closure must verify
    that traceability records include their relationships and that public
    claims are explicitly limited to the selected RFC 7644 feature profile.

## Consequences for the Wayfinder implementation frontier

The dependency order implied by the source, rather than by any prior plan, is:

1. RFC 7643 attribute/schema identity, metadata, registry, value/null, and
   lifecycle semantics.
2. Raw request-target/query ownership, RFC 3986 URI handling, and one
   case-insensitive schema-aware attribute-path resolver.
3. Typed SCIM messages, media negotiation facts, SCIM Error, and HTTP-neutral
   operation outcomes/adapter contracts.
4. CREATE, retrieval/ListResponse, PUT, DELETE, and discovery using the shared
   lifecycle and registry.
5. Filter, projection, sorting, and index pagination; POST search consumes the
   same query model rather than defining another one.
6. PATCH using the same path resolver and lifecycle engine, after the errata
   decisions above.
7. Bulk using the same dispatcher/outcome/error contracts, with limits measured
   at the raw request boundary and execution kept adapter-owned.
8. Security/privacy/tenancy contracts and a final exact-source human audit at
   the reviewed implementation SHA.

The canonical `docs/rfcs/rfc7644.md` inventory should derive one card per row
or split a row further when implementation/tests prove independently separable
duties.  It must also create source-manifest entries for every section,
normative reference, both update RFCs, and all 18 exact EIDs; this report does
not itself promote any traceability stage or coverage percentage.
