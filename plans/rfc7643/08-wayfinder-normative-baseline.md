# RFC 7643 normative and errata baseline

Research resolution for [Establish the exhaustive RFC 7643 normative and errata baseline](https://github.com/salasebas/scimera/issues/49).

## Result

The RFC 7643 baseline for `scimera` is the published RFC Editor text plus the
sixteen **Verified** RFC Editor errata listed below.  The twelve **Held for
Document Update** errata are compatibility-profile candidates, the seven
**Reported** errata are hypotheses, and the five **Rejected** errata are
explicit non-changes.  No Held or Reported proposal may silently alter the
default RFC 7643 profile.

RFC 7643 is directly updated only by [RFC 9865](https://www.rfc-editor.org/info/rfc9865)
and [RFC 9967](https://www.rfc-editor.org/info/rfc9967).  Within this map's
runtime implementation scope, their additions are limited to conditional
`ServiceProviderConfig` fields in
[RFC 9865 §4](https://www.rfc-editor.org/rfc/rfc9865.html#section-4) and
[RFC 9967 §4](https://www.rfc-editor.org/rfc/rfc9967.html#section-4).
Their direct IANA effects remain part of traceability: RFC 9865 §6 updates the
SCIM Schema URI references for `ListResponse`, `SearchRequest`, and
`ServiceProviderConfig`; RFC 9967 §7 updates `ServiceProviderConfig` and
creates the SCIM Event URIs registry.  Neither updating RFC had an RFC Editor
erratum on 2026-07-26.  Their other protocol and profile duties remain in
their own RFC records and outside this map's implementation scope.

The checked-in 122-ID RFC 7643 completion catalog is a useful **candidate
decomposition**, but it is not itself the normative denominator.  It mixes
source duties with definitions, aggregate dependency records, derived
hardening, and project-evidence gates.  Several rows also aggregate multiple
independently testable outcomes.  It must therefore be reconciled by the later
human inventory review before `Normative inventory: complete`; matching the
number 122 cannot establish semantic completeness.

## Audit provenance and cut-off

- Cut-off: `2026-07-26`.
- Controlling text: [RFC 7643 HTML](https://www.rfc-editor.org/rfc/rfc7643.html)
  and [plain text](https://www.rfc-editor.org/rfc/rfc7643.txt), read literally
  from front matter through authors' addresses.  The downloaded plain text
  SHA-256 was `df799c112a3fa5be3c0fe054c08b1f4eb5d07590c4c8343a014c4537bf638ae3`.
- Status and updates: [RFC 7643 information page](https://www.rfc-editor.org/info/rfc7643).
- Errata: [complete RFC 7643 RFC Editor query](https://www.rfc-editor.org/errata/rfc7643)
  and every exact EID page listed below.  The query reconciled to 40 unique
  EIDs and to the repository catalog.
- Current registry: [IANA SCIM Schema URI registry](https://www.iana.org/assignments/scim/scim.xhtml),
  last updated 2026-05-21 at the cut-off.  It confirms the three data-resource
  URIs, the three server-related URIs, and the added RFC 9865/RFC 9967
  references on `ServiceProviderConfig`.
- Existing `plans/rfc7643` files were used only as hypotheses to challenge and
  reconcile against the sources.  They are not authority for any conclusion
  here.

This report resolves source facts for wayfinding.  It does not promote
`docs/rfcs/rfc7643.md`, claim implementation coverage, supply independent
review, or replace the final human identification of every affected RFC
required by `docs/standards-conformance.md`.

## Boundary interpretation

`scimera` owns deterministic representation, parsing, typed identity,
schema-definition validation, resource validation, normalization, comparison,
projection, and HTTP-neutral contracts.  An adapter owns routing, persistence,
atomic uniqueness, identifier issuance, referential lookups, authorization,
and response-header integration.  A deployment owns TLS, credential storage,
operational privacy, tenancy, and security policy.  A requirement remains
mandatory when an external owner must finish it; the crate must expose the
data or contract and must not claim end-to-end enforcement.

Producer duties do not create unspoken consumer rejection rules.  For example,
`MUST generate`, `MUST NOT generate`, or `SHOULD canonicalize` is not authority
to reject inbound data unless a receiver, schema, processing, or security rule
also requires that result.

## Definitions and identity model

[RFC 7643 §1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.2)
fixes the vocabulary that later cards must preserve:

| Term | Source meaning and protocol consequence |
|---|---|
| Service Provider | HTTP application that provides identity information through SCIM; this is normally an adapter/deployment role, not the crate itself. |
| Client | Application that initiates SCIM HTTP requests to manage identity data. |
| Provisioning Domain | Administrative domain external to the service provider for legal or technical reasons; it scopes `externalId`. |
| Resource Type | Metadata defining resource name, endpoint, base schema, extensions, and composition. |
| Resource | Service-provider-managed artifact containing one or more attributes. |
| Endpoint | Base-URI-relative path over which operations act on resources. `/Schemas` is optional; protocol routing is adapter-owned. |
| Schema | Collection of attribute definitions for a whole or partial resource, including type, cardinality, mutability, and returned behavior. |
| Singular Attribute | Zero or one values. |
| Multi-valued Attribute | Zero or more values. |
| Simple Attribute | Primitive-valued singular or multi-valued attribute; it cannot contain subattributes. |
| Complex Attribute | Singular or multi-valued composition of simple attributes. |
| Sub-Attribute | Simple attribute contained by a complex attribute. |

[RFC 7643 §§2–3](https://www.rfc-editor.org/rfc/rfc7643.html#section-2)
then establishes three distinct identity domains that an implementation must
not collapse:

1. Attribute and subattribute names use the US-ASCII `ATTRNAME` grammar and
   compare case-insensitively.
2. Schema identifiers and extension-container keys are URIs/URNs.  Their
   equality follows the incorporated URI/URN rules, not blanket lowercase
   attribute-name folding.
3. Reference **values** are case-exact SCIM values even though an HTTP URI's
   own scheme-specific equivalence can include normalization.  Comparison and
   preservation must remain separate operations.

The published prose also contains source facts that the 122-ID mechanical
catalog omits or compresses into project rows.  The human inventory must give
these facts independent trace entries rather than treating the catalog count
as proof of coverage:

- [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1) uses
  `REQUIRED` and `OPTIONAL` to classify an attribute or schema element; when
  requiredness is not specified, the attribute is optional.
- [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1) defines
  `DEFAULT` in §7 as the default behavior of an attribute-characteristic
  keyword value.
- [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1) says quotation
  marks used to identify protocol literals **MUST NOT** be transmitted as part
  of the value.
- [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1) warns that
  figures can contain formatting whitespace and shortened example URIs; exact
  fixtures cannot copy those artifacts as wire data.
- [§2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.1) defines an
  assigned attribute as having at least one simple or complex value.  Read
  together with [§2.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.5),
  absent, `null`, and an empty array are unassigned state, not three distinct
  assigned values.

## Section-by-section candidate obligation register

The following register reconciles every stable ID in the current 122-ID
catalog to a source fact.  `NONE` means enforceable unkeyed prose, a datatype
definition, schema metadata, cardinality, an invariant, or a definition rather
than a BCP 14 keyword.  Rows marked `project` or `derived` must remain outside
the RFC obligation coverage denominator unless a later human review gives
them a source-derived replacement.  The owner is the boundary that completes
the outcome, not necessarily the actor named by the RFC.

### Conventions, definitions, schema, values, and resource shape

| Candidate ID | Exact source / level | Actor, condition, and direction | Owner / enforcement | Required outcome |
|---|---|---|---|---|
| `rfc7643-1.1-001` | [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1), `NONE` | Implementer, whenever interpreting uppercase keywords; review | shared / documentation | Apply RFC 2119 meanings and preserve the original keyword. |
| `rfc7643-1.1-002` | [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1), `project` | Inventory reviewer; review | shared / documentation | Audit unkeyed schemas, tables, ABNF, definitions, cardinality, and invariants; this is project method, not an RFC wire duty. |
| `rfc7643-1.1-003` | [§1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.1), `project` | Release reviewer; conformance claim | shared / documentation | Bound claims to evidence and scope; do not count this as an RFC obligation. |
| `rfc7643-1.2-001` | [§1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.2), `definition` | Parser, validator, caller; all resource handling | shared / typed model | Preserve the vocabulary and distinguish raw JSON decoding from contextually validated resources. |
| `rfc7643-1.2-002` | [§1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-1.2), `MUST NOT` | Schema author; defining a simple attribute | crate / definition validation | Prohibit subattributes on simple attributes. |
| `rfc7643-2-001` | [§2](https://www.rfc-editor.org/rfc/rfc7643.html#section-2), `NONE` | Intended receiver; inbound request validation | shared / validation + adapter context | Validate using the applicable schemas and attribute characteristics in the RFC 7644 request context. |
| `rfc7643-2-002` | [§2.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3), `SHOULD NOT` | Extension author; selecting a datatype | crate / registration policy | Default to the eight standard datatypes; any extension must be an explicit justified deviation. |
| `rfc7643-2.1-001` | [§2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.1), `MUST` + ABNF | Schema author/parser; every attribute name | crate / parse + lookup | Enforce `ALPHA *("$" / "-" / "_" / DIGIT / ALPHA)`, US-ASCII, and case-insensitive name identity.  Registered `$ref` is the unresolved exception described below. |
| `rfc7643-2.1-002` | [§2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.1), `MUST` | Resource producer; outbound resource | shared / validation + serialization | Include a valid `schemas` attribute as constrained by §3. |
| `rfc7643-2.2-001` | [§2.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.2), `NONE` | Schema consumer; omitted characteristic | crate / definition normalization | Apply exact defaults: `required=false`, no canonical values, `caseExact=false`, `readWrite`, `returned=default`, `uniqueness=none`, `type=string`. |
| `rfc7643-2.2-002` | [§§2.2, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.2), `NONE` | Receiver; `required=true` under an operation | shared / operation validation | Enforce requiredness in the actual RFC 7644 lifecycle context, not as context-free JSON decoding. |
| `rfc7643-2.2-003` | [§§2.2, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.2), `NONE` | Filter/comparison engine; comparable value | crate / comparison | Apply value `caseExact` semantics without changing case-insensitive attribute-name identity. |
| `rfc7643-2.2-004` | [§§2.2, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.2), `NONE` | Operation, projection, and persistence boundaries | shared / typed contracts | Apply mutability, returned, and uniqueness at their responsible boundaries. |
| `rfc7643-2.3.1-001` | [§2.3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.1), `MAY` + datatype | Parser/serializer; string value | crate / parse + serialize | Use a JSON UTF-8 string; support definition-selected formats and intentionally open/closed canonical-value policy. |
| `rfc7643-2.3.2-001` | [§2.3.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.2), datatype | Parser/serializer; Boolean value | crate / parse + definition validation | Accept JSON `true` or `false`; case sensitivity and uniqueness are inapplicable. |
| `rfc7643-2.3.3-001` | [§2.3.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.3), datatype | Parser/serializer; decimal value | crate / lexical parse | Require a real JSON number with at least one digit on both sides of the period; case sensitivity is inapplicable. |
| `rfc7643-2.3.4-001` | [§2.3.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.4), `MUST NOT` | Parser/serializer; integer value | crate / lexical parse | Prohibit fractional and exponent parts; case sensitivity is inapplicable. |
| `rfc7643-2.3.5-001` | [§2.3.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.5), `MUST` | Parser/serializer; dateTime value | crate / parse | Require a JSON string in the incorporated XSD `dateTime` value space containing both date and time. |
| `rfc7643-2.3.5-002` | [§§2.3, 2.3.5, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.5), schema metadata | Schema producer/consumer; datatype token | crate / serialization + comparison | Emit the canonical spelling `dateTime`; schema consumers compare the token case-insensitively because `type.caseExact=false`. |
| `rfc7643-2.3.6-001` | [§2.3.6](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.6), `MUST` | Parser/serializer; default binary definition | crate / definition-aware parse | Use RFC 4648 §4 base64 in a JSON string; binary is case-exact and has no uniqueness. |
| `rfc7643-2.3.6-002` | [§2.3.6](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.6), `MAY` | Schema author/parser; definition selects URL-safe encoding or padding policy | crate / definition metadata + parse | Allow RFC 4648 §5 base64url only when selected; permit omitted trailing padding unless the definition says otherwise. |
| `rfc7643-2.3.7-001` | [§2.3.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.7), `MUST` | Reference parser/resolver; reference value present | shared / URI parse + supplied base | Require an absolute or relative target URI; resolve relative references from the service root before the resource endpoint; preserve case-exact value semantics. |
| `rfc7643-2.3.7-002` | [§2.3.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.7), `MUST`/`MAY` | HTTP reference consumer/provider; dereference requested | adapter / resolver contract | Reference must be HTTP-addressable and GET must yield the target or an appropriate HTTP response; referential integrity for SCIM targets is optional policy. |
| `rfc7643-2.3.7-003` | [§§2.3.7, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.7), schema metadata | Schema author/validator; `referenceTypes` present | crate / definition validation | Permit `referenceTypes` only for references and constrain targets to named resource types, `external`, or `uri`. |
| `rfc7643-2.3.8-001` | [§2.3.8](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.8), `MUST NOT` | Client/server; complex object generation or analysis | crate / parse + serialize | Treat component order as insignificant and never require a specific order. |
| `rfc7643-2.3.8-002` | [§2.3.8](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.8), `MUST NOT` | Schema author; complex definition | crate / definition validation | Prohibit nested complex subattributes; do not emit or enforce complex-level case sensitivity or uniqueness.  Rejecting those inapplicable fields is derived project hardening, not an RFC consumer duty. |
| `rfc7643-2.4-001` | [§2.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.4), `SHALL`/`MUST` | Parser; multi-valued attribute | crate / parse + validation | Use a JSON array of primitives or objects; object elements are complex and predefined subattributes retain their specified meanings. |
| `rfc7643-2.4-002` | [§2.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.4), `MUST`/`SHALL` | Validator; `primary` used | crate / validation | Allow at most one `primary=true`; treat omitted `primary` as false. |
| `rfc7643-2.4-003` | [§2.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.4), `SHOULD` | Provider; returning multi-valued data | shared / normalization policy | Canonicalize returned values when appropriate by default; deviations require named policy. |
| `rfc7643-2.4-004` | [§2.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.4), `MAY`/`SHOULD NOT` | Provider; returning repeated element values | shared / normalization policy | Permit same value under different types; normally avoid duplicate `(type,value)` pairs. |
| `rfc7643-2.4-005` | [§2.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.4), `SHALL` | Reference comparator; comparing `$ref` | crate / URI comparison | Canonicalize under RFC 3986 §6.2 and treat versioned/unversioned SCIM resource URIs as comparable. |
| `rfc7643-2.5-001` | [§2.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.5), `SHALL` | Receiver/normalizer; absent, null, or empty multi-valued input | crate / normalization | Treat unassigned, null, and empty array as equivalent state; null/empty assignment unassigns. |
| `rfc7643-2.5-002` | [§2.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.5), `MAY` | JSON producer; unassigned attribute | crate / serialization policy | May omit the attribute for compactness without declaring equivalent forms invalid. |
| `rfc7643-3-001` | [§3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3), schema shape | Parser/serializer; every SCIM resource | crate / parse + serialize | Represent a resource as a JSON object composed from resource type, schemas, common, core, and extension attributes. |
| `rfc7643-3-002` | [§3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3), `REQUIRED`/`MUST`/`MUST NOT` | Validator; every resource `schemas` value | crate / validation | Require a non-empty unique URI set containing only the ResourceType base schema and applicable extensions; order must not affect behavior. |
| `rfc7643-3-003` | [§3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3), schema shape | Parser/serializer; extension data present | crate / lossless model | Keep each extension object under its schema URI key and do not silently discard it. |
| `rfc7643-3-004` | [§§2.1, 3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3), `MUST` + identity invariant | Parser/validator; root and nested keys | crate / classification + lookup | Match attribute names case-insensitively while preserving URI-keyed extension-container identity. |
| `rfc7643-3-005` | [§§3, 3.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.3), `MUST`/`SHALL` | Resource; extension attributes assigned | crate / validation | Assigned extension attributes require both extension-URI membership in `schemas` and the URI-keyed container.  Whether an otherwise declared extension may omit that container is a derived compatibility decision, not explicit RFC permission. |
| `rfc7643-3-006` | [§§1.2, 3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1) + Verified EID 8361, editorial constants | Implementation; exposing RFC 7643 discovery names | shared / constants | Preserve `/ServiceProviderConfig`, `/ResourceTypes`, and optional `/Schemas` spellings as source constants; RFC 7644, not this row, owns protocol routing/discovery behavior. |
| `rfc7643-3.1-001` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), multiple `MUST`/`MUST NOT` | Provider/client; accepted and returned resource | shared / lifecycle contract | Provider issues a non-empty, stable, non-reassignable, provider-global `id`; client cannot set it; value cannot contain reserved `bulkId`; return always and compare case-exactly. |
| `rfc7643-3.1-002` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MAY`/`MUST NOT`/`MUST` | Provisioning client/provider; `externalId` present | shared / provenance + scope contract | Accept non-empty client-issued `externalId`; provider must not issue it and must scope interpretation to the provisioning domain.  Preserve `caseExact=true` and `readWrite` mutability. |
| `rfc7643-3.1-003` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MUST`/`SHALL` | Schema registry; defining common attributes | shared / registration + precedence | Define common attributes for all resources except the two named discovery exceptions; §3.1 characteristics override older duplicates. |
| `rfc7643-3.1-004` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MUST` | Provider; after accepting create/modification | adapter / lifecycle, crate contract | Assign `id` and `meta` with applicable subattributes before provider output. |
| `rfc7643-3.1-005` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), schema metadata | Provider; provider output | shared / response validation | Assign `meta.resourceType` equal to the registered ResourceType name; read-only and case-exact. |
| `rfc7643-3.1-006` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MUST` | Provider; lifecycle metadata output | shared / dateTime + persistence contract | `created` is dateTime; `lastModified` is latest update and equals `created` until the first modification. |
| `rfc7643-3.1-007` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MUST` | Provider/HTTP adapter; response output | shared / reference + header contract | `meta.location` is the returned resource URI and equals `Content-Location`. |
| `rfc7643-3.1-008` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `MUST` when versioning | Provider/HTTP adapter; version emitted | shared / opaque token + ETag contract | `meta.version` equals ETag; use case-sensitive `W/` when the validator is not strong. |
| `rfc7643-3.1-009` | [§3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.1), `SHALL` | Provider; client supplies `meta` | crate / operation normalization | Ignore client-provided `meta` rather than persist it or invent a rejection requirement. |
| `rfc7643-3.2-001` | [§3.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.2), schema model | Provider; adding a resource class | shared / validated registration | Define a consistent ResourceType name, endpoint, base schema, extensions, and corresponding Schema representation.  Atomic registry admission is project hardening outside the RFC denominator. |
| `rfc7643-3.3-001` | [§3.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.3), `MUST`/`MAY` | Validator; base/extension membership | crate / registry lookup | Require the base schema and permit additive in-use extensions; determine the base independently of array position.  Looking up ResourceType through `meta.resourceType` is one permitted mechanism. |
| `rfc7643-3.3-002` | [§3.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.3), two `SHOULD` | Extension author; registration | crate / default advisory policy | Avoid redefining RFC 7643 attributes and follow RFC conventions unless a narrow justified policy permits deviation. |
| `rfc7643-3.3-003` | [§3.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-3.3), `SHALL` | Parser/serializer; non-base extension | crate / parse + serialize | Use the extension schema URI as its JSON container; never flatten extension attributes. |

### Standard resources and discovery

| Candidate ID | Exact source / level | Actor, condition, and direction | Owner / enforcement | Required outcome |
|---|---|---|---|---|
| `rfc7643-4.1.1-001` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MUST`/`REQUIRED` | User validator/provider; every User | shared / validation + atomic storage | Require non-empty case-insensitive `userName`, unique across the provider's entire set of Users. |
| `rfc7643-4.1.1-002` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MAY`/`SHOULD` | Provider; `name` components/formatted output | shared / recommendation policy | Permit either form; when both are returned they normally describe the same name. |
| `rfc7643-4.1.1-003` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MAY`/`SHOULD` | Provider; `displayName` present | shared / validation + recommendation policy | Present value is non-empty and normally the full display name or primary textual label. |
| `rfc7643-4.1.1-004` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `SHOULD NOT` | User producer; `nickName` | shared / recommendation policy | Do not use nickname as the username by default. |
| `rfc7643-4.1.1-005` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), datatype/invariant | Parser/producer; `profileUrl`, `title`, `userType` | shared / reference + metadata | `profileUrl` is a canonicalized URL/reference to the online profile; title/userType retain their declared string semantics. |
| `rfc7643-4.1.1-006` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), datatype | Parser/application; `preferredLanguage` present | shared / parse + optional helper | Use RFC 7231 Accept-Language field-value syntax without the header name; RFC 4647 matching is an optional application/helper capability. |
| `rfc7643-4.1.1-007` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), datatype/`MAY` | Parser; `locale` present | crate / parse + compatibility policy | Require an RFC 5646 tag with no whitespace; underscore separators are an optional compatibility acceptance. |
| `rfc7643-4.1.1-008` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), datatype/policy | Parser/provider; `timezone` or `active` | shared / parse + provider policy | Use an IANA time-zone identifier; `active` is Boolean and its operational meaning is provider-defined. |
| `rfc7643-4.1.1-009` | [§§4.1.1, 9.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `SHALL NOT`/`MUST NOT`/`SHOULD` + Verified EID 8450 | Provider; password output/storage | shared / projection + protected-storage contract | Never return password in any form; a locally held value is normally hashed or encrypted; never store cleartext. |
| `rfc7643-4.1.1-010` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), enclosing `SHOULD` | Provider; client sets/changes password | shared / staged processing contract | Normally prepare for international comparison, validate password policy, and hash or encrypt before storage. |
| `rfc7643-4.1.1-011` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MUST` | Provider; immediately forwarding cleartext | deployment / transport capability | Forward only over a secured connection. |
| `rfc7643-4.1.1-012` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MUST` | Provider; temporarily persisting password | adapter/deployment / protected storage | Protect the temporary value, such as with encryption. |
| `rfc7643-4.1.1-013` | [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), `MAY` | Provider; password equality capability enabled | adapter / optional credential operation | Prepare filter value, generate a salted hash, and compare to the stored hash without exposing plaintext. |
| `rfc7643-4.1.2-001` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `SHOULD`/`MAY` | Provider/client; email value | shared / open canonical policy | Normally use and canonicalize RFC 5321 form; keep type vocabulary extensible and allow canonical display. |
| `rfc7643-4.1.2-002` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `SHOULD`/`MAY` | Provider/client; phone value | shared / canonical policy | Normally use/canonicalize RFC 3966 form; display may carry the canonical form. |
| `rfc7643-4.1.2-003` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `SHOULD`/`MAY` | Provider; IM value/type | shared / canonical policy | Normally remove whitespace/lowercase when appropriate; use listed open type vocabulary and allow extensions. |
| `rfc7643-4.1.2-004` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `MUST`/`MAY`/`SHOULD NOT` | Provider; photo reference | shared / URI + media resolver + recommendation | Target must be an image file; allow same image in sizes; normally avoid arbitrary user photos; reference is case-exact. |
| `rfc7643-4.1.2-005` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `MUST` | Validator; `addresses.country` present | crate / validation | Require ISO 3166-1 alpha-2 format. |
| `rfc7643-4.1.2-006` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), two `MAY` | Parser/serializer; formatted/street address | crate / preservation | Permit and preserve newlines. |
| `rfc7643-4.1.2-007` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `MUST`/`SHOULD`/`MAY` | Provider; User `groups` and Group resource exposed | shared / lifecycle + reference contract | Treat as read-only; Group-only id/URI when exposed; mutate through Group; distinguish direct/indirect semantics. |
| `rfc7643-4.1.2-008` | [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2), `MUST`/`MUST NOT` | Parser; X.509 element | shared / base64 + DER certificate validation | Each value is exactly one DER certificate in RFC 4648 §4 base64, never a multi-certificate container. |
| `rfc7643-4.2-001` | [§4.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.2), `REQUIRED` | Group validator; every Group | crate / validation | Require `displayName`; Verified EID 5368 corrects the schema representation. |
| `rfc7643-4.2-002` | [§4.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.2), `MAY` + immutable metadata | Provider/client; Group `members` mutation | shared / lifecycle validation | Permit adding/removing member elements while prohibiting modification of member subattributes. |
| `rfc7643-4.2-003` | [§4.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.2), unkeyed/`MAY` | Provider; member reference | shared / reference + optional required policy | `value` is a SCIM id and `$ref` a User/Group URI; provider may require non-empty selected member subattributes. |
| `rfc7643-4.2-004` | [§4.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.2), definition | Adapter/deployment; membership semantics | adapter / authorization policy | Nested-group support and authorization semantics are optional/provider-defined; do not claim the crate enforces them. |
| `rfc7643-4.3-001` | [§4.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.3), schema definition | Parser/producer; Enterprise User extension | crate / schema + serialization | Use the exact extension URI and declared optional enterprise fields. |
| `rfc7643-4.3-002` | [§4.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.3), `RECOMMENDED` | Provider; `manager.value` | shared / recommendation + identity comparison | Normally include the manager User id when manager is represented; compare case-exactly after Verified EID 8472. |
| `rfc7643-4.3-003` | [§4.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.3), `RECOMMENDED` | Provider; `manager.$ref` | shared / recommendation + reference | Normally include the manager User URI; reference is case-exact. |
| `rfc7643-4.3-004` | [§4.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.3), `OPTIONAL` | Provider/client; manager display name | crate / projection + operation normalization | Optional, read-only `manager.displayName`; prevent modification, with operation-specific ignore/error handling determined by RFC 7644. |
| `rfc7643-5-001` | [§5](https://www.rfc-editor.org/rfc/rfc7643.html#section-5), schema shape | Provider; ServiceProviderConfig output | shared / discovery projection | Use exact core URI; all attributes read-only; `id` not required; output must describe real capability state. |
| `rfc7643-5-002` | [§5](https://www.rfc-editor.org/rfc/rfc7643.html#section-5), multiple `REQUIRED` | Provider; capability discovery | shared / typed capability source | Include required `patch`, `bulk`, `filter`, `changePassword`, `sort`, and `etag` containers and required subfields, including limits even in false-supported branches. |
| `rfc7643-5-003` | [§5](https://www.rfc-editor.org/rfc/rfc7643.html#section-5), `REQUIRED`/`SHOULD` | Provider; authentication discovery | shared / discovery + HTTP authorization policy | Include authentication schemes and normally make them public without prior auth when security permits. |
| `rfc7643-5-004` | [§5](https://www.rfc-editor.org/rfc/rfc7643.html#section-5), `REQUIRED`/`OPTIONAL` | Provider; each authentication scheme | shared / schema + HTTP-reference validation | Require type/name/description and recognize the five specified type values; do not close the vocabulary without a named policy.  `specUri` and `documentationUri` are optional HTTP-addressable references. |
| `rfc7643-6-001` | [§6](https://www.rfc-editor.org/rfc/rfc7643.html#section-6), `REQUIRED`/`OPTIONAL` + Verified EID 8475 | Provider; ResourceType output | shared / discovery + source profile | Read-only resource; prose requires all except local id, description, schemaExtensions.  `name` is case-exact and server-unique after EID 8475.  Figure 10 conflict remains explicit. |
| `rfc7643-6-002` | [§6](https://www.rfc-editor.org/rfc/rfc7643.html#section-6), `REQUIRED` | Provider; `endpoint` | shared / reference + adapter base | HTTP-addressable endpoint relative to service Base URL; case-exact and server-unique after Verified EID 8475. |
| `rfc7643-6-003` | [§6](https://www.rfc-editor.org/rfc/rfc7643.html#section-6), `MUST`/`REQUIRED` | Provider; ResourceType `schema` | shared / registry equality | Required case-exact URI equal to the associated Schema resource id. |
| `rfc7643-6-004` | [§6](https://www.rfc-editor.org/rfc/rfc7643.html#section-6), `MUST`/`MAY`/`REQUIRED` | Provider/validator; each schema extension | shared / registry + resource validation | Require extension schema/required fields; URI equals Schema id; `required=true` activates extension and required-attribute presence, false permits omission. |

### Schema metamodel, lifecycle, examples, security, IANA, and references

| Candidate ID | Exact source / level | Actor, condition, and direction | Owner / enforcement | Required outcome |
|---|---|---|---|---|
| `rfc7643-7-001` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), unkeyed invariant | Provider; every schema URI used | shared / registry + discovery | Supply exactly one corresponding immutable/read-only Schema resource using the Schema core URI. |
| `rfc7643-7-002` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MUST`/`REQUIRED` | Provider; Schema resource output | shared / discovery | Schema id is a required URI with common id behavior; other fields read-only/default-returned.  Local Figure-10 id conflict remains separate. |
| `rfc7643-7-003` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MUST`/`OPTIONAL` | Provider; Schema names/descriptions | shared / source profile | Top-level name/description are optional but must be supplied when applicable; Attribute descriptions are supplied when applicable.  Figure-10 name conflict remains explicit. |
| `rfc7643-7-004` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `SHOULD` | Schema author; complex attribute | crate / recommendation-aware definition validation | Normally define `subAttributes`; never use that recommendation to permit nested complex children. |
| `rfc7643-7-005` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MAY`/metadata | Schema author/consumer; type/canonical/reference metadata | crate / definition validation | Use eight corrected type tokens; canonical values are suggested/open unless source closes them; `referenceTypes` is a multi-valued reference-only constraint. |
| `rfc7643-7-006` | [§§7, 8.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), schema metamodel | Schema producer; each Attribute/subAttribute object | crate / exact metadata serialization | Preserve the complete field metadata and omit inapplicable characteristics; apply Verified EIDs 5606, 5607, 6004, 8415, and 8435. |
| `rfc7643-7-007` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), two `SHALL`/`MAY` | Filter/storage; value comparison | crate / comparison + preservation | Use declared case sensitivity in filters; preserve submitted case for exact values; insensitive values may be case-normalized. |
| `rfc7643-7-008` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `SHALL NOT` | Operation normalizer; readOnly input | crate / operation normalization | Do not modify the value; operation-specific RFC 7644 handling decides ignore versus other outcome. |
| `rfc7643-7-009` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MAY` | Operation normalizer; readWrite field | crate / operation | Allow read/update; this is default mutability. |
| `rfc7643-7-010` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MAY`/`SHALL NOT` | Operation normalizer; immutable field | crate / prior-state operation | Permit definition at creation or record replacement; prohibit later update. |
| `rfc7643-7-011` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MAY`/`SHALL NOT` | Operation/projection; writeOnly field | crate / input + projection | Permit update and never return the value. |
| `rfc7643-7-012` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), returned metadata | Response projection; always/never | crate / projection | Always-returned ignores selection; never-returned is omitted; filter support for never is optional. |
| `rfc7643-7-013` | [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), returned metadata | Response projection; default/request | crate / projection | Apply exact GET and write-response selection semantics. |
| `rfc7643-7-014` | [§§2.2, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `MAY`/`SHOULD` | Provider/client; uniqueness metadata | adapter / atomic storage + HTTP mapping | Default `uniqueness` is `none`; when metadata explicitly declares `server` or `global`, apply the corresponding recommended scope.  Provider may reject a conflict with 400 and a client may enforce more. |
| `rfc7643-7-015` | [§§2.1, 7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7), `derived` | Registry; definition admission | crate / hardening | Reject sibling case-fold collisions and invalid type/characteristic combinations as project hardening, not a newly invented BCP 14 rule. |
| `rfc7643-8-001` | [§8.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-8.7), example representation/project evidence | Standard schema fixture reviewer | shared / provenance-tagged fixtures | Use §§2–7 plus Verified errata as normative metadata authority.  Retain §8.7.1 as example evidence; exact reproduction is a project fixture gate outside the RFC denominator because the section permits provider variation. |
| `rfc7643-8-002` | [§§8.1–8.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-8.1), `project` | Test corpus; examples | shared / evidence | Preserve source and Verified-corrected examples as non-normative evidence; do not count as RFC obligations. |
| `rfc7643-8-003` | [§§8.4–8.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-8.4), `project` | Test corpus; examples/representations | shared / evidence | Exercise all examples and corrected variants without allowing examples to override prose. |
| `rfc7643-8-004` | [§8](https://www.rfc-editor.org/rfc/rfc7643.html#section-8), `project` | Fixture reviewer | shared / evidence governance | Record RFC/Verified/Held/Reported/Rejected provenance; not an RFC wire duty. |
| `rfc7643-9.1-001` | [§9.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.1), incorporation | SCIM deployment; protocol operation | deployment / RFC 7644 boundary | Apply RFC 7644 §7 security considerations; do not misattribute its HTTP duties to RFC 7643. |
| `rfc7643-9.1-002` | [§9.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.1), `derived` | Parser/registry; hostile input | crate / limits + fail-closed policy | Bound sizes/depth and reject ambiguity as project security hardening, not a literal RFC 7643 requirement. |
| `rfc7643-9.2-001` | [§9.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.2), `MUST NOT` | Credential storage; password retained | adapter/deployment / storage | Never store password cleartext. |
| `rfc7643-9.2-002` | [§9.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.2), `SHOULD` | Administrator; credential system | deployment / documented policy | Follow incorporated RFC 6819 credential-storage recommendations by default. |
| `rfc7643-9.2-003` | [§§4.1.1, 9.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.2), `derived` | Diagnostics/logging; secret-bearing path | crate / redaction | Prevent diagnostic leaks as project hardening supporting never-return/protected-storage duties. |
| `rfc7643-9.3-001` | [§9.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.3), lowercase guidance/definition | Client/provider; any SCIM data | shared / privacy policy | Treat all attributes as sensitive PII context and normally minimize sharing/acceptance; lowercase text is not BCP 14. |
| `rfc7643-9.3-002` | [§9.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-9.3), suggested mitigations | Provider/deployment; identifiers and persisted data | adapter/deployment / privacy + authorization | Consider tenant/client binding, separate identifiers, `externalId` access control, need-to-know access, and protected backups; do not promote suggestions to MUST. |
| `rfc7643-10.2.1-001` | [§10.2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-10.2.1), `shall`/`MAY` + grammar | SCIM URN producer/registry | shared / URI parse + constants | Use `urn:ietf:params:scim:{type}:{name}{:other}` with runtime type `schemas` or `api`, required US-ASCII name, optional colon-delimited remainder, and RFC 2141 equivalence. |
| `rfc7643-10.2.1-002` | [§10.2.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-10.2.1), `MUST NOT`/`MUST` | IANA/designated contact; allocated names | informational / registration process | Never reallocate a name or change assigned meaning; runtime crate only documents this owner. |
| `rfc7643-10.3.1-001` | [§10.3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-10.3.1), `MUST`/`REQUIRED`/`MAY` | Submitter/designated expert; schema registration | informational / IANA process | Core/API schemas need expert review and an RFC.  New value datatypes that modify existing properties and modifications to RFC-defined schemas require an RFC; other URNs within `urn:ietf:params:scim` but outside core/API may use simple review. |
| `rfc7643-10.3.1-002` | [§10.3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-10.3.1), `MUST`/`MAY`/`SHOULD` | RFC author; registering schema URIs | informational / publication process | Include completed templates, optionally expand them, and normally include defined attributes. |
| `rfc7643-10.4-001` | [§10.4](https://www.rfc-editor.org/rfc/rfc7643.html#section-10.4), registry table | Library; standard identifier exposure | crate / constants + registry | Preserve exact registered URIs for User, Enterprise User, Group, ServiceProviderConfig, ResourceType, and Schema. |
| `rfc7643-11.1-001` | [§11.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-11.1), normative references | Implementer; affected syntax/operation | shared / per-reference boundary | Apply only the incorporated surfaces of the seventeen formal normative references listed below. |
| `rfc7643-11.1-002` | [§2.3.5](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.5), `MUST` incorporation | DateTime parser; value present | crate / parse | Apply W3C XML Schema 1.1 `dateTime` §3.3.7 despite its bibliography placement outside §11.1. |

## Complete standard schema surface checklist

The obligation register groups related duties; it is not an attribute-by-
attribute fixture inventory.  The following literal checklist prevents a
grouped row from hiding a missing standard field.  Characteristics come from
the named sections and §8.7 representations, with the §2.2 defaults only when
the source does not override them.  The checklist intentionally does not
invent omitted characteristics for `schemas`.

| Surface | Complete attribute names to preserve and validate |
|---|---|
| Common resource shape, [§§3–3.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-3) | `schemas`; `id`; `externalId`; `meta.resourceType`, `meta.created`, `meta.lastModified`, `meta.location`, `meta.version` |
| User singular, [§4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1) | `userName`; `name.formatted`, `name.familyName`, `name.givenName`, `name.middleName`, `name.honorificPrefix`, `name.honorificSuffix`; `displayName`; `nickName`; `profileUrl`; `title`; `userType`; `preferredLanguage`; `locale`; `timezone`; `active`; `password` |
| User multi-valued, [§4.1.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.2) and [§8.7.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-8.7.1) | `emails(value, display, type, primary)`; `phoneNumbers(value, display, type, primary)`; `ims(value, display, type, primary)`; `photos(value, display, type, primary)`; `addresses(formatted, streetAddress, locality, region, postalCode, country, type)` with inherited `primary` disputed below; `groups(value, $ref, display, type)`; `entitlements(value, display, type, primary)`; `roles(value, display, type, primary)`; `x509Certificates(value, display, type, primary)` |
| Group, [§4.2](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.2) | `displayName`; `members.value`, `members.$ref`, `members.type`, and the inherited/representation-sensitive `members.display` |
| Enterprise User, [§4.3](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.3) | `employeeNumber`; `costCenter`; `organization`; `division`; `department`; `manager.value`, `manager.$ref`, `manager.displayName` |
| ServiceProviderConfig, [§5](https://www.rfc-editor.org/rfc/rfc7643.html#section-5) | `documentationUri`; `patch.supported`; `bulk.supported`, `bulk.maxOperations`, `bulk.maxPayloadSize`; `filter.supported`, `filter.maxResults`; `changePassword.supported`; `sort.supported`; `etag.supported`; `authenticationSchemes.type`, `.name`, `.description`, `.specUri`, `.documentationUri`, plus applicable inherited `primary` |
| ResourceType, [§6](https://www.rfc-editor.org/rfc/rfc7643.html#section-6) | `id`; `name`; `description`; `endpoint`; `schema`; `schemaExtensions.schema`, `schemaExtensions.required` |
| Schema metamodel, [§7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7) | `id`; `name`; `description`; `attributes[]` with `name`, `type`, `subAttributes`, `multiValued`, `description`, `required`, `canonicalValues`, `caseExact`, `mutability`, `returned`, `uniqueness`, and `referenceTypes` |
| Conditional update fields, [RFC 9865 §4](https://www.rfc-editor.org/rfc/rfc9865.html#section-4) and [RFC 9967 §4](https://www.rfc-editor.org/rfc/rfc9967.html#section-4) | `pagination.cursor`, `.index`, `.defaultPaginationMethod`, `.defaultPageSize`, `.maxPageSize`, `.cursorTimeout`; `securityEvents.asyncRequest`, `.eventUris` |

The generic §2.4 subattribute set is conditional: it applies only “if not
otherwise defined”.  Therefore fixtures must record whether each core
multi-valued attribute explicitly includes, inherits, or conflicts over a
member; they must not mechanically stamp all five defaults onto every array.

## Incorporated references and cross-RFC relationships

The formal [§11.1 normative-reference list](https://www.rfc-editor.org/rfc/rfc7643.html#section-11.1)
contains exactly seventeen RFCs.  Their entire conformance models are not
imported; only the surfaces used by RFC 7643 are:

| Source | Incorporated surface | Owner |
|---|---|---|
| [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) | Requirement-keyword meaning in §1.1 | shared review method |
| [RFC 2141](https://www.rfc-editor.org/rfc/rfc2141.html) | SCIM URN syntax and lexical equivalence named by §10.2.1 | crate parse; IANA assignment external |
| [RFC 3553](https://www.rfc-editor.org/rfc/rfc3553.html) | IETF registered-protocol-parameter namespace process | IANA/informational |
| [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629.html) | UTF-8 for SCIM strings | crate JSON/string boundary |
| [RFC 3966](https://www.rfc-editor.org/rfc/rfc3966.html) | Phone-number form/canonicalization | shared helper/policy |
| [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986.html) | URI syntax, relative resolution, and §6.2 comparison | crate with caller-supplied base; adapter dereference |
| [RFC 4647](https://www.rfc-editor.org/rfc/rfc4647.html) | Language-range matching | optional crate helper/adapter |
| [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648.html) | Base64 §4 and selected base64url §5 | crate |
| [RFC 5234](https://www.rfc-editor.org/rfc/rfc5234.html) | ABNF core rules | crate |
| [RFC 5280](https://www.rfc-editor.org/rfc/rfc5280.html) | One DER X.509 certificate per element | shared parser/PKI boundary |
| [RFC 5321](https://www.rfc-editor.org/rfc/rfc5321.html) | Email form/canonicalization | shared helper/policy, not SMTP |
| [RFC 5646](https://www.rfc-editor.org/rfc/rfc5646.html) | Language tags | crate |
| [RFC 6557](https://www.rfc-editor.org/rfc/rfc6557.html) | IANA time-zone naming/database context | shared validator/deployment data |
| [RFC 7159](https://www.rfc-editor.org/rfc/rfc7159.html) | JSON types and representation | crate/serde boundary |
| [RFC 7231](https://www.rfc-editor.org/rfc/rfc7231.html) | HTTP-addressability and Content-Location relationship | shared crate/HTTP adapter |
| [RFC 7232](https://www.rfc-editor.org/rfc/rfc7232.html) | ETag equivalence and weak/strong validator rules | shared crate/HTTP adapter |
| [RFC 7644](https://www.rfc-editor.org/rfc/rfc7644.html) | Request-context validation, operations, filtering, endpoint/version behavior, password preparation, and protocol security | shared; separate RFC 7644 inventory controls protocol operations |

Additional references outside the formal §11.1 list are nevertheless invoked
by binding or operational RFC 7643 prose and must be tracked only to that
extent:

- [W3C XML Schema Datatypes 1.1 §3.3.7](https://www.w3.org/TR/xmlschema11-2/#dateTime)
  controls the §2.3.5 `MUST` value space.  That value space permits a value
  without a timezone; RFC 7643 adds date-and-time presence but does not add a
  UTC-offset requirement.
- ISO 3166-1 controls only the §4.1.2 `MUST` alpha-2 country condition; it
  does not import the whole ISO conformance model.
- [RFC 2277](https://www.rfc-editor.org/rfc/rfc2277.html) supplies the §2.3.1
  character-set policy used alongside RFC 3629; the crate's concrete duty is
  still UTF-8 SCIM string handling.
- The [IANA Time Zone Database](https://www.iana.org/time-zones) is the named
  value source for §4.1.1 `timezone`; freshness and deployment data are not
  implied by a static Rust type.
- [RFC 5226](https://www.rfc-editor.org/rfc/rfc5226.html) supplies the
  designated-expert process referenced by §10.3.1; it creates an IANA review
  boundary, not a runtime wire rule.
- [RFC 6819 §5.1.4.1](https://www.rfc-editor.org/rfc/rfc6819.html#section-5.1.4.1)
  is incorporated by the §9.2 uppercase `SHOULD` for credential storage.

The baseline follows the editions RFC 7643 actually cites.  Later
obsolescence—such as RFC 8141 replacing RFC 2141, RFC 8259 replacing RFC 7159,
and RFC 9110 replacing RFC 7231/RFC 7232—does not silently rewrite RFC 7643.
A current-HTTP or current-JSON compatibility profile may use a successor only
after documenting that the incorporated behavior remains compatible.

Direct relationship summary:

- RFC 7643 **depends on** RFC 7644 where resource/schema rules require request,
  operation, HTTP, filtering, versioning, or security context.
- RFC 9865 §4 **updates** RFC 7643 §5 with optional pagination discovery.
- RFC 9967 §4 **updates** RFC 7643 §5 with optional security-event discovery.
- RFC 9944 is registered in the current IANA registry but does not update RFC
  7643 and is outside this map except where a future RFC 7643 implementation
  change directly affects its trace record.

## Standards-track update overlays

### RFC 9865 §4

When cursor pagination is implemented, the provider `SHOULD` add optional
`pagination`.  Its required children are Boolean `cursor` and `index`;
optional children are case-insensitive `defaultPaginationMethod` (`cursor` or
`index`) and positive integers `defaultPageSize`, `maxPageSize`, and
`cursorTimeout`.  Clients `MUST NOT` infer that absent optional values mean no
defaults, limits, timeout, or default method.  Capability truth is
adapter-owned; types/validation are crate-owned.

### RFC 9967 §4

Optional `securityEvents` means the provider supports/configures Security
Events; absence means it does not.  Optional case-insensitive `asyncRequest`
uses `none`, `long`, or `request`.  Optional multi-valued `eventUris` lists SET
Event URIs the server can generate and deliver; it is informational capability
data, not subscription authorization.  Runtime event capability is
adapter/deployment-owned.  RFC 9967 §7.3 defines the distinct
`urn:ietf:params:scim:event:{class}:{name}{:other}` grammar with `feed`, `prov`,
and `misc` classes.  A feature implementing RFC 9967 needs a separate
`EventUri` parser; the RFC 7643 Schema/API URN parser must not be silently
widened.

## Errata ledger and local treatment

### Verified: normative baseline overlays (16)

| EID | Section | Baseline effect |
|---|---|---|
| [5368](https://www.rfc-editor.org/errata/eid5368) | §8.7.1 | Group `displayName.required=true`. |
| [5606](https://www.rfc-editor.org/errata/eid5606) | §8.7.1 | Add `binary` to `attributes.type` canonical values. |
| [5607](https://www.rfc-editor.org/errata/eid5607) | §8.7.2 | `referenceTypes.multiValued=true`. |
| [6004](https://www.rfc-editor.org/errata/eid6004) | §8.7.1 | Remove inapplicable `uniqueness` from complex User `name`, `emails`, and `addresses`. |
| [7522](https://www.rfc-editor.org/errata/eid7522) | §8.7.2 | `ResourceType.schemaExtensions.multiValued=true`; it does **not** resolve its requiredness conflict. |
| [8361](https://www.rfc-editor.org/errata/eid8361) | §3.1 | Correct endpoints to `/ServiceProviderConfig` and `/ResourceTypes`. |
| [8415](https://www.rfc-editor.org/errata/eid8415) | §8.7.1 | For subattributes, add `binary` and remove prohibited `complex` from type values. |
| [8417](https://www.rfc-editor.org/errata/eid8417) | §8.7.2 | Add outer `schemas` and `meta` to Schema resources for ServiceProviderConfig, ResourceType, and Schema. |
| [8450](https://www.rfc-editor.org/errata/eid8450) | §4.1.1 | Clarify protected password processing as hashed **or** encrypted. |
| [8471](https://www.rfc-editor.org/errata/eid8471) | §8.7.1 | User `groups.$ref.referenceTypes` contains only `Group`. |
| [8472](https://www.rfc-editor.org/errata/eid8472) | §8.7.1 | Enterprise `manager.value.caseExact=true`. |
| [8475](https://www.rfc-editor.org/errata/eid8475) | §§6, 8.7.2 | ResourceType `name` and `endpoint` are case-exact and server-unique. |
| [5990](https://www.rfc-editor.org/errata/eid5990) | §8.2 | Correct example country `USA` to `US`. |
| [5991](https://www.rfc-editor.org/errata/eid5991) | §8.3 | Correct example country `USA` to `US`. |
| [6727](https://www.rfc-editor.org/errata/eid6727) | §8.7.2 | Correct Schema `description` metadata description text. |
| [8435](https://www.rfc-editor.org/errata/eid8435) | §7 | Add `binary` to the prose datatype list. |

### Held for Document Update: isolated compatibility candidates (12)

| EID | Section | Proposal and treatment |
|---|---|---|
| [6001](https://www.rfc-editor.org/errata/eid6001) | §8.7.1 | Correct several reference rows to caseExact=true. Base already requires that from §2.3.7; retain Held provenance without treating it as the authority. |
| [6403](https://www.rfc-editor.org/errata/eid6403) | §4.3 | Change manager `value`/`$ref` from RECOMMENDED to REQUIRED. Keep optional recommendation in Base; any stricter behavior is named compatibility policy. |
| [8279](https://www.rfc-editor.org/errata/eid8279) | §7 | Clarify `server` uniqueness across resources using a schema and allow tenant restriction. Do not rewrite Base until verified; expose explicit storage scope. |
| [8280](https://www.rfc-editor.org/errata/eid8280) | §§1.1, 2.2 | Distinguish support, value presence, and `required` characteristic. Use as explanatory compatibility guidance, not replacement text. |
| [8281](https://www.rfc-editor.org/errata/eid8281) | §7 | Clarify `required` through RFC 7644 PUT semantics. Keep as operation-profile guidance. |
| [8358](https://www.rfc-editor.org/errata/eid8358) | §8.7.1 | Remove misleading READ-ONLY descriptions from multi-valued `display` rows whose metadata says readWrite. Preserve published Base metadata and record ambiguity. |
| [8359](https://www.rfc-editor.org/errata/eid8359) | §8.7.1 | Set manager `value`/`$ref.required=true`. Same containment as EID 6403. |
| [8363](https://www.rfc-editor.org/errata/eid8363) | §8.7.2 | Set Schema/ResourceType local `id.uniqueness=server`. Keep distinct from common-id precedence and held removal proposals. |
| [8366](https://www.rfc-editor.org/errata/eid8366) | §8.7.2 | Set ResourceType endpoint uniqueness to server. Apply Base only through later Verified EID 8475. |
| [8418](https://www.rfc-editor.org/errata/eid8418) | §8.7.2 | Remove local Schema `id` declaration in favor of common id. Do not silently promote; require named source-resolution profile. |
| [8419](https://www.rfc-editor.org/errata/eid8419) | §8.7.2 | Remove local ResourceType `id` declaration in favor of common id. Same treatment as EID 8418. |
| [6005](https://www.rfc-editor.org/errata/eid6005) | §8.7.1 | Add `addresses.primary`. §2.4 supplies the default-subattribute basis; retain Held status for the table correction and keep the source ambiguity visible. |

### Reported: hypotheses only (7)

| EID | Section | Proposal and containment |
|---|---|---|
| [5999](https://www.rfc-editor.org/errata/eid5999) | §8.7.1 | Add `schemas` to User/Group/Enterprise Schema-resource examples. Test as hypothesis; use §§3/7 and Verified 8417 for actual common-resource rules. |
| [6000](https://www.rfc-editor.org/errata/eid6000) | §8.7.1 | Set `x509Certificates.value.caseExact=true`. Base already follows §2.3.6 binary semantics. |
| [6007](https://www.rfc-editor.org/errata/eid6007) | §8.7.1 | Correct preferred-language example `en_US` to `en-US`. Do not call it Verified; validate actual §4.1.1 grammar independently. |
| [6011](https://www.rfc-editor.org/errata/eid6011) | §8.7.1 | Add Group `members.display` as readOnly. Base §2.4 default plus §4.2 instead supports immutable; keep readOnly as named hypothesis. |
| [8011](https://www.rfc-editor.org/errata/eid8011) | §8.7.2 | Add authentication-scheme `type` and canonical values. Implement semantics from §5; retain Reported status for the missing representation. |
| [8924](https://www.rfc-editor.org/errata/eid8924) | §2.1 | Allow optional leading `$` in ATTRNAME. Until verified, special-case the registered `$ref` name or expose a named wider grammar; do not silently broaden every attribute name. |
| [9018](https://www.rfc-editor.org/errata/eid9018) | §8.7.2 | Add required `etag` capability. Implement semantics from §5 and retain Reported provenance for the representation omission. |

### Rejected: required non-changes (5)

| EID | Section | Non-change |
|---|---|---|
| [4979](https://www.rfc-editor.org/errata/eid4979) | §8.5 | Keep singular `/ServiceProviderConfig`; Verified EID 8361 reinforces it. |
| [7921](https://www.rfc-editor.org/errata/eid7921) | §8.5 | Do not remove multi-valued `authenticationSchemes.primary` merely because §5 does not restate it. |
| [8360](https://www.rfc-editor.org/errata/eid8360) | §8.7.2 | Keep Attribute/subAttribute `description.caseExact=true`; this does not govern top-level Schema description. |
| [8362](https://www.rfc-editor.org/errata/eid8362) | §6 | Rejected as authority for ResourceType name uniqueness; later Verified EID 8475 independently supplies the final rule. |
| [6438](https://www.rfc-editor.org/errata/eid6438) | §3.1 | Generated HTML-link issue only; no canonical plain-text or protocol change. |

## Metadata conflicts that implementation must not flatten

1. **`$ref` versus ATTRNAME.**  Published §2.1 requires a leading alpha while
   the standard `$ref` name starts with `$`.  EID 8924 is only Reported.  Base
   must preserve `$ref` without presenting the proposed generalized grammar as
   verified.
2. **Reference URI versus HTTP target.**  §2.3.7 first permits identifiers
   such as URNs and `referenceTypes=["uri"]`, then says every reference URI
   must identify an HTTP-addressable resource.  Figure 10 declares
   ResourceType `schema` and `schemaExtensions.schema` as `reference` while
   their normative examples and required equality use Schema-resource URNs.
   One undifferentiated URI/reference type cannot enforce both statements.
3. **ResourceType `schemaExtensions.required`.**  §6 says the attribute is
   optional; corrected Figure 10 keeps `required=true` and changes only
   `multiValued=true` via EID 7522.  Keep named prose-semantic and
   Figure-10-exact profiles until human review chooses how public discovery is
   represented.
4. **Schema `name.required`.**  §7 says OPTIONAL; Figure 10 has
   `required=true`.  Do not create an undocumented hybrid.
5. **Common versus local `id`.**  §3.1 common-id characteristics conflict with
   local Schema/ResourceType `id` rows in Figure 10.  EIDs 8418/8419 proposing
   removal are Held.  Outer resource members and nested `attributes[]`
   definitions are different levels; any compose-once policy must be named.
6. **Reference/binary caseExact.**  §2.3.7 and §2.3.6 already make them exact.
   Held EID 6001 and Reported EID 6000 reveal bad table rows but do not create
   the Base semantics.
7. **User `groups.value` identity.**  §4.1.2 says the value is a Group `id`,
   whose §3.1 value identity is case-exact, while the §8.7.1 row says
   `caseExact=false`.  Keep the literal representation and semantic conflict
   visible rather than weakening all identifiers.
8. **Manager requiredness.**  §4.3 says `value`/`$ref` are RECOMMENDED; Held
   EIDs 6403/8359 propose REQUIRED.  Base follows the recommendation.
9. **Group member display mutability.**  §2.4's default `display` is immutable
   and §4.2 makes member subattributes immutable; the representation omits the
   row and Reported EID 6011 proposes readOnly.  Keep the hypothesis separate.
10. **Addresses primary.**  §2.4 supplies default multi-valued subattributes,
   but “if not otherwise defined” and the explicit address list create
   ambiguity; EID 6005 is Held.  Rejected EID 7921 confirms omission from a
   section list is not automatically removal of a predefined subattribute.
11. **ServiceProviderConfig table omissions.**  `authenticationSchemes.type`
   and `etag` are binding in §5 even though Reported EIDs 8011/9018 identify
   their omission from §8.7.2.
12. **Schema and ResourceType outer common fields.**  Verified EID 8417 adds
    `schemas` and `meta`; it must not be interpreted as automatically accepting
    Held EIDs 8418/8419.
13. **Unspecified `schemas` characteristics.**  §2.1 and §3 define its
    required cardinality, URI-set membership, uniqueness, and order
    insignificance, but do not state every `caseExact`, `mutability`, or
    `returned` characteristic.  Implement those explicit invariants without
    fabricating a complete metadata row.
14. **SCIM URN type vocabulary.**  §10.2.1's runtime grammar restricts
    `{type}` to `schemas` or `api`, while its “Process of Identifier
    Assignment” also reserves `param` and mentions singular `schema`.  Do not
    silently accept or reject those extra spellings as runtime Schema/API URNs;
    an explicit source profile must resolve the internal inconsistency.

## Decisions still requiring human tickets

The source audit answers what the standards say but exposes decisions that
must be made before implementation tickets can claim exact metadata:

1. Separate schema/identifier URIs from dereferenceable references in the
   public model.  A recommended simple shape is `SchemaUri`, `UriReference`,
   and `HttpReference` (or equivalently clear names), with conversion only
   where the source permits it; do not make all URNs pass an HTTP-target check.
2. Choose and document the public source-resolution profile for
   ResourceType `schemaExtensions.required`, Schema `name.required`, and the
   duplicate common/local `id` definitions.  Exact-source fixtures must keep
   each alternative visible.
3. Decide whether Base accepts only the registered `$ref` exception or exposes
   the wider optional-leading-dollar grammar from Reported EID 8924.  The
   conservative recommendation is the registered exception plus a named
   compatibility policy.
4. Decide the source profile for `groups.value`, Group `members.display`,
   address `primary`, unspecified `schemas` characteristics, and an extension
   URI listed in `schemas` whose container and all values are absent.  Preserve
   literal and semantic variants in fixtures until each decision is recorded.
5. Resolve the §10.2.1 `schemas|api` versus `param|schema` vocabulary conflict
   without conflating RFC 7643 Schema/API URNs with RFC 9967 Event URIs.
6. Redesign the 122-ID mechanical denominator after human review: split rows
   that contain multiple independently testable duties, tag definitions, and
   remove project/derived evidence rows from RFC coverage while preserving
   them as closure gates.
7. Define typed adapter contracts for provider-global `id`, User-global
   `userName`, generic `server`/`global` uniqueness, reference dereference,
   lifecycle metadata, ETag/Content-Location, discovery truth, and protected
   credentials.  These are mandatory handoffs, not reasons to mark the rows
   inapplicable.
8. Complete the literal human review and independent review on the exact final
   implementation SHA before promoting the RFC record.  Any semantic change
   after that review invalidates its digest and review status.

## Recommended dependency frontier

Source dependencies support the following implementation order, while RFC
7644 foundations may proceed whenever their dependencies are satisfied:

1. Correct standard metadata and keep every source conflict/profile explicit.
2. Separate raw decoding from validated construction.
3. Introduce case-insensitive US-ASCII `AttributeName` identity without
   folding URI-keyed extension containers.
4. Introduce schema-URI/URN identity, general URI-reference parsing, and a
   distinct HTTP-addressable reference contract.
5. Validate Schema and ResourceType definitions at registry admission.
6. Implement scalar lexical spaces, null/unassigned equivalence, multi-valued
   invariants, and reference comparison.
7. Implement lifecycle-aware normalization/projection with typed external
   handoffs.
8. Complete User, Group, Enterprise, discovery, password, privacy, and
   conformance-corpus evidence.

The frontier is evidence-driven rather than tied to the older plan numbering;
the plan files remain hypotheses and can be replaced as tickets resolve.
