# Standards Conformance Policy

This document defines how `scimera` interprets and implements requirements from
the SCIM RFCs. It is the maintainer policy for every new or changed resource,
schema, wire representation, parser, validator, protocol helper, extension, and
compatibility decision.

The goal is precise, traceable conformance within the boundary the crate
actually owns:

- applicable mandatory requirements are satisfied at the responsible boundary;
- recommendations are followed by default and relaxed only through an explicit
  policy with a documented reason;
- optional capabilities are exposed intentionally;
- requirements keep their original actor, condition, direction, and scope;
- library, adapter, and deployment responsibilities remain distinct;
- no implementation preference is presented as an RFC requirement; and
- every behavior claim is connected to exact standards and repository evidence.

This policy governs implementation decisions. The
[RFC traceability method](rfcs/README.md), per-RFC records, and
[requirement template](rfcs/TEMPLATE.md) remain the canonical record of
individual obligations, ownership, implementation evidence, gaps, and review
state.

## Normative Sources

Use the exact published RFC text, RFC Editor errata status and recorded local
treatment, standards-track updates, and incorporated normative references that
govern the feature under review. A blog post, generated summary, issue comment,
or keyword search is not implementation authority.

[BCP 14](https://www.rfc-editor.org/info/bcp14), comprising RFC 2119 and
RFC 8174, defines the requirement-keyword interpretation used by the SCIM
documents. The currently tracked SCIM specification set is:

| Standard | Scope | Official text | Errata | Local record |
|---|---|---|---|---|
| RFC 7642 | Definitions, concepts, scenarios, and requirements | [RFC 7642](https://www.rfc-editor.org/rfc/rfc7642.html) | [Errata](https://www.rfc-editor.org/errata/rfc7642) | [Traceability](rfcs/rfc7642.md) |
| RFC 7643 | Core schema, resources, attributes, and discovery models | [RFC 7643](https://www.rfc-editor.org/rfc/rfc7643.html) | [Errata](https://www.rfc-editor.org/errata/rfc7643) | [Traceability](rfcs/rfc7643.md) |
| RFC 7644 | SCIM protocol operations and HTTP behavior | [RFC 7644](https://www.rfc-editor.org/rfc/rfc7644.html) | [Errata](https://www.rfc-editor.org/errata/rfc7644) | [Traceability](rfcs/rfc7644.md) |
| RFC 9865 | Cursor-based pagination | [RFC 9865](https://www.rfc-editor.org/rfc/rfc9865.html) | [Errata](https://www.rfc-editor.org/errata/rfc9865) | [Traceability](rfcs/rfc9865.md) |
| RFC 9944 | Device and EndpointApp schema extensions | [RFC 9944](https://www.rfc-editor.org/rfc/rfc9944.html) | [Errata](https://www.rfc-editor.org/errata/rfc9944) | [Traceability](rfcs/rfc9944.md) |
| RFC 9967 | SCIM profile for Security Event Tokens | [RFC 9967](https://www.rfc-editor.org/rfc/rfc9967.html) | [Errata](https://www.rfc-editor.org/errata/rfc9967) | [Traceability](rfcs/rfc9967.md) |

This table is a navigation aid and a record of the RFCs currently tracked in
`docs/rfcs/`. It is not a claim that every listed RFC is completely implemented
and it does not limit future support. Before implementing a newly applicable
SCIM RFC or standards-track update, add its traceability record and extend this
policy's source table in the same change.

RFC 7642 is Informational, but it invokes requirement terminology and contains
statements that still require assessment. The other listed RFCs are Standards
Track documents. Status does not replace a literal review of whether a
particular statement is normative, who it obligates, and when it applies.

An RFC may import requirements from another RFC or dependent standard. Follow
those requirements only to the extent incorporated by the applicable SCIM
text, record the relationship in the affected requirement card, and use the
exact version named by the source. Do not treat an informative citation as
silently importing another specification's entire conformance model.

An erratum does not modify local behavior merely because it appears in the RFC
Editor catalog. Apply it according to its upstream status and the local
treatment recorded by the per-RFC traceability method. Reported, rejected, and
local draft corrections are not silently promoted to published requirements.

Drafts, local errata proposals, and proposed architecture decisions may guide
explicitly experimental work, but they must remain labeled as proposals and
cannot override published standards or reviewed errata treatment.

Before implementing or reviewing SCIM behavior:

1. Identify the exact RFC, section, table, schema declaration, ABNF rule, or
   other normative source.
2. Check the RFC Editor errata catalog and any standards-track update.
3. Check whether another tracked RFC constrains, extends, or delegates the rule.
4. Determine the obligated actor, applicability condition, and required
   outcome.
5. Assign the correct crate, adapter, deployment, shared, or informational
   owner.
6. Record enough provenance in the RFC card, test, PR, or focused code comment
   for another maintainer to reproduce the interpretation.

## Requirement Vocabulary

The canonical levels and their policy meaning are:

| Source language | Canonical level | Project policy |
|---|---|---|
| `MUST`, `REQUIRED`, `SHALL` | `must` | Required whenever the stated applicability condition holds |
| `MUST NOT`, `SHALL NOT` | `must-not` | Prohibited whenever the stated applicability condition holds |
| `SHOULD`, `RECOMMENDED` | `should` | Expected default; deviation needs an explicit, justified policy |
| `SHOULD NOT`, `NOT RECOMMENDED` | `should-not` | Default prohibition; deviation needs an explicit, justified policy |
| `MAY`, `OPTIONAL` | `may` | Optional capability or behavior, not an obligation to implement every option |
| Normative prose, schema, ABNF, table, or invariant without a keyword | `unkeyed-normative` | Enforceable according to its actual source, actor, condition, and owner |
| Terminology or non-obligatory context | `definition` | Interpretation context, not automatically an implementation duty |

Only uppercase keywords have the special BCP 14 meaning when the RFC invokes
BCP 14. Lowercase words must not be promoted mechanically. Conversely, the
absence of an uppercase keyword does not make normative schemas, tables, ABNF,
or binding prose optional.

An optional field can activate mandatory behavior. For example, an attribute
may be optional to emit while its presence triggers required parsing,
validation, comparison, privacy, or processing rules. Once the condition is
true, the activated mandatory requirement is not optional.

## Interpret The Rule Before Implementing It

Never implement a rule from its keyword alone. Establish all of the following:

- **Actor:** client, service provider, resource producer, resource consumer,
  adapter, deployment, SET issuer, SET recipient, or another named party.
- **Direction:** outbound generation, inbound parsing, inbound validation,
  response construction, or local operation.
- **Condition:** the exact event, field, operation, capability, or prior state
  that makes the rule applicable.
- **Scope:** RFC, resource type, schema extension, endpoint, operation, profile,
  pagination mode, or event type.
- **Layer:** JSON/schema shape, protocol processing, business operation,
  persistence, authorization, cryptographic processing, or deployment policy.
- **Owner:** `crate`, `adapter`, `deployment`, `shared`, or `informational`.
- **Outcome:** generate, accept, preserve, ignore, validate, compare, reject,
  transform, expose, store, authorize, or document.

A requirement for one actor does not automatically create a rejection rule for
another actor:

- `MUST generate` does not imply that a consumer `MUST reject` every other
  representation.
- `MUST NOT generate` does not imply that a consumer `MUST reject` the
  prohibited output.
- a producer `SHOULD` does not imply that a consumer should reject a producer
  that deviates.

Reject input only when an applicable schema, consumer, processing, security, or
profile rule requires rejection. When a more permissive consumer is allowed,
do not invent strictness and label it SCIM conformance. Separately documented
resource limits and fail-closed security controls may be library invariants,
but their rationale must not be misrepresented as an RFC wire requirement.

Cross-RFC behavior must be evaluated as a set. An extension can activate base
schema or protocol duties, and a profile can narrow behavior defined elsewhere.
Update every affected record rather than documenting only the RFC that supplied
the most visible field or API.

## Policy By Requirement Level

### Mandatory Requirements

For an applicable `must`, `must-not`, or `unkeyed-normative` obligation:

- implement or enforce it at the boundary assigned by the RFC record;
- do not add a switch that disables a mandatory guarantee in an API claiming
  that behavior;
- make invalid crate-owned states unrepresentable or return an explicit crate
  error when the RFC requires failure;
- preserve adapter- or deployment-owned requirements as explicit contracts
  instead of pretending the crate enforces them;
- test the narrowest positive and negative cases that prove the implemented
  boundary; and
- do not broaden the rule beyond its actor, condition, owner, or scope.

A mandatory end-to-end requirement is still mandatory when part of it lies
outside this crate. The correct response is to expose the necessary data,
contract, or control; assign the remaining responsibility to the adapter or
deployment; and avoid claiming complete enforcement until all required
evidence exists.

### Recommendations

For an applicable `should` or `should-not`:

- make the recommendation the default for crate-owned behavior;
- allow deviation only through an explicit, typed, and narrowly named policy,
  builder option, or compatibility profile;
- avoid a generic `strict` boolean that relaxes unrelated recommendations;
- document the exact recommendation, the reason for deviation, and understood
  interoperability or security consequences;
- record the deviation in the affected requirement card; and
- test both the conforming default and any supported exception.

A recommendation is not synonymous with a feature flag. Requirement strength
and activation mechanism are separate decisions.

### Optional Capabilities

For an applicable `may`:

- do not infer that the project must implement every optional SCIM capability;
- expose supported optional behavior through an intentional API,
  configuration, builder, compatibility profile, or feature flag;
- keep unsupported and partial capabilities explicit;
- preserve optional wire data when an applicable processing rule requires it;
  and
- enforce every mandatory rule activated when the capability is selected or
  the optional data is present.

### Unspecified And Application Policy

Terms such as `implementation-defined`, `application-specific`, and
`out of scope` identify a decision left to another boundary; they do not create
a new RFC requirement level.

For those decisions:

- do not invent an RFC validation or rejection rule;
- expose a typed policy or adapter hook when callers must decide;
- document crate defaults as project policy, not standards conformance; and
- distinguish protocol behavior from authorization, tenancy, storage,
  transport, key management, privacy operations, and other deployment policy.

## Feature-Scoped Conformance

`scimera` is a protocol engine. It provides typed resources and messages,
validation and operation helpers, and optional HTTP-neutral metadata. It is not
by itself a routed SCIM service, persistence layer, authorization system,
tenant boundary, queue, token issuer or verifier, or operational deployment.

Support and conformance claims must identify their actual scope:

- the governing RFC and any extension or profile;
- the responsible actor and owner;
- inbound, outbound, or local direction;
- the resource, schema, endpoint, operation, event, or pagination mode;
- whether the claim covers representation, parsing, validation, operation, or
  end-to-end behavior; and
- known adapter and deployment obligations.

Parsing or serializing a SCIM structure does not prove that an endpoint,
operation, extension, or end-to-end profile is implemented. A broad claim such
as "SCIM compliant" requires completed, independently reviewed normative
inventories and evidence for the precise scope claimed. A green test suite or
structural traceability check is necessary evidence, not certification.

## Traceability Is Part Of The Change

Every change that adds, removes, or alters SCIM behavior must update all
affected records under `docs/rfcs/` in the same change. Follow the
[traceability method](rfcs/README.md) and copy cards from the
[template](rfcs/TEMPLATE.md).

Each affected obligation must record:

- the exact source locator and original requirement language;
- canonical level, actor, applicability condition, and requirement categories;
- owner and enforcement point;
- coverage and evidence status;
- public API and implementation evidence;
- focused tests;
- a fixture when a wire representation materially proves behavior, or a
  structured reason that no fixture applies;
- cross-RFC relationships; and
- any gap, deviation, errata impact, or unresolved interpretation.

Section-level overview tables are navigation, not a substitute for individual
requirement cards. Passing `scripts/check_rfc_traceability.py` proves structural
consistency only; semantic interpretation and identification of every affected
RFC still require human review.

## Existing Behavior And Compatibility

This policy governs new work. It does not silently redefine existing behavior
or authorize a repository-wide conformance migration.

Do not change an existing default, accepted input, emitted representation,
error, feature boundary, or public API solely because the policy now exists
unless the task explicitly authorizes that behavioral change. When existing
behavior appears to conflict with an RFC:

1. preserve it while investigating;
2. cite the exact normative evidence and affected RFC records;
3. describe interoperability, compatibility, and security impact;
4. determine whether the current behavior is a deliberate compatibility policy
   or an untracked gap; and
5. propose an explicit migration, deprecation, or security fix with regression
   tests.

Do not weaken a mandatory guarantee in new behavior to match a legacy
exception. Keep compatibility escape hatches separate, narrowly named, and
traceable.

## Change And Review Checklist

Every change that adds or alters SCIM behavior should answer:

1. What exact RFC text, schema, table, ABNF, erratum, update, or normative
   reference governs the behavior?
2. Which tracked RFC records are affected?
3. What is the original keyword and canonical requirement level?
4. Who is the obligated actor, and which owner enforces the rule?
5. What exact condition makes the rule applicable?
6. What direction, resource, schema, endpoint, operation, profile, or extension
   is in scope?
7. What outcome does the source require: generation, acceptance, processing,
   preservation, comparison, rejection, storage, authorization, or another
   action?
8. Does the implementation enforce only that rule without inventing a stricter
   consumer requirement?
9. Is a recommendation the default, with every exception explicit and
   justified?
10. Is optional behavior intentional, and are activated mandatory rules still
    enforced?
11. Are crate, adapter, and deployment responsibilities explicit?
12. Do API, implementation, tests, fixtures, and documentation provide exact
    traceability without overstating coverage?
13. Does the change preserve existing behavior unless a compatibility or
    security migration was explicitly authorized?

When evidence is ambiguous, investigate the full RFC context, RFC Editor errata
status, related standards, and existing interoperability behavior before
changing validation. Do not guess, and do not convert uncertainty into a new
rejection rule or conformance claim.
