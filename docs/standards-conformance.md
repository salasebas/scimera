# Standards conformance policy

Before implementing or reviewing a SCIM change, identify the exact rule and
the code that enforces it. Use the [operation matrix](support-matrix.md) to
find related paths and the [RFC index](standards-traceability.md) to locate
their evidence. Read the sections that govern the change.

## Normative sources

1. Check the published text, including schema tables, ABNF, security prose,
   and examples in their context. Check the official errata and
   [local treatment](rfcs/README.md#inventory-and-source-manifest-stages).
   A reported correction or draft cannot change the base protocol.
2. Follow standards-track updates and only the parts of normative references
   incorporated by the governing text. Use the cited version. Check base and
   extension rules together. For example, cursor behavior spans RFC 7644
   search, RFC 7643 discovery, and RFC 9865.
3. Compare the [full errata catalog](rfcs/coverage.md#source-freshness) before
   a release or when resuming an audit. Add a record and index entry before
   relying on a newly applicable RFC. Assess RFC 7642 in context even though its
   status is Informational.

## Requirement vocabulary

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
[BCP 14](https://www.rfc-editor.org/info/bcp14). Lowercase words must not be promoted mechanically. Conversely, the
absence of an uppercase keyword does not make normative schemas, tables, ABNF,
or binding prose optional.

An optional field can activate mandatory behavior. For example, an attribute
may be optional to emit while its presence triggers required parsing,
validation, comparison, privacy, or processing rules. Once the condition is
true, the activated mandatory requirement is not optional.

## Interpret the rule before implementing it

Identify the obligated actor, direction, operation, feature, trigger, and
required outcome. Assign enforcement to the crate, adapter, deployment, or
an explicit combination. Distinguish generation, validation, serialization,
and the final effect on stored data.

A producer obligation alone cannot justify a consumer rejection. Check for an
applicable consumer, processing, schema, profile, or security rule. Document
local limits and fail-closed controls as library policy. If the text remains
ambiguous, record the question and its impact before changing behavior.

## Implementation comparisons

When the governing text leaves a choice that affects interoperability,
compare two independent implementations of the same operation, role, and
direction. Cite the versions and relevant code or tests in the PR. If only
one implementation covers the case, document that gap. Neither a majority
nor a single implementation can override a requirement or justify a new
rejection on its own.

For a specific integration, reproduce the exchange with a sanitized fixture.
For example, check whether [Microsoft Entra ID](https://learn.microsoft.com/entra/identity/app-provisioning/scim-support-in-entra-id)
acts as the client or service provider. Record the configuration and source
date. Test the default behavior separately from any opt-in accommodation.

## Policy by requirement level

### Mandatory requirements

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

### Optional capabilities

For an applicable `may`:

- do not infer that the project must implement every optional SCIM capability;
- expose supported optional behavior through an intentional API,
  configuration, builder, compatibility profile, or feature flag;
- keep unsupported and partial capabilities explicit;
- preserve optional wire data when an applicable processing rule requires it;
  and
- enforce every mandatory rule activated when the capability is selected or
  the optional data is present.

### Unspecified and application policy

Terms such as `implementation-defined`, `application-specific`, and
`out of scope` identify a decision left to another boundary; they do not create
a new RFC requirement level.

For those decisions:

- do not invent an RFC validation or rejection rule;
- expose a typed policy or adapter hook when callers must decide;
- document crate defaults as project policy, not standards conformance; and
- distinguish protocol behavior from authorization, tenancy, storage,
  transport, key management, privacy operations, and other deployment policy.

## Feature-scoped conformance

Limit each claim to the tested actor, direction, operation, API, configuration,
and RFC. Name the remaining work at the adapter or deployment boundary.
A serialized payload proves its shape. Endpoint, security, and interoperability
claims require their own evidence.

## Traceability is part of the change

Update every affected [RFC record](rfcs/README.md) in the same PR. Use the
[template](rfcs/TEMPLATE.md) for exact sources, ownership, enforcement, API,
tests, fixtures or explicit reasons, and cross-RFC relationships. For an
unassessed inventory, record the observation in the overview. Leave the
obligation open until its card and supporting evidence pass review.

[Closing a record](rfcs/README.md#close-a-record) requires a person to confirm
the affected RFC set and to review the literal inventory and evidence at an
exact commit.
The [dashboard](rfcs/coverage.md) separates structural checks from review.
Publish no percentage while the inventory is incomplete.

## Existing behavior and compatibility

Preserve existing defaults, accepted inputs, outputs, errors, and public APIs
unless a change is authorized. For a conflict, document the source, current
behavior, interoperability and security impact, and affected callers.
Distinguish deliberate compatibility policy from a gap. Propose a migration
with regression tests before changing the contract. Keep mandatory guarantees
intact on new paths.

## Change and review checklist

- Which actors, directions, clauses, updates, and errata apply?
- What activates each rule, and where does enforcement stop?
- What does the caller observe under defaults and explicit exceptions?
- Which test would fail without the change? Which fixture does it consume?
- Who reviewed the affected RFC set, evidence, and remaining gaps?
