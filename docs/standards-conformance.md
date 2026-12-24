# Standards conformance policy

Before implementing or reviewing a SCIM change, identify the exact rule and
the code that enforces it. Use the [support matrix](support-matrix.md) to find
related paths, tests, and gaps. Read the sections that govern the change.

## Normative sources

1. Check the published text, including schema tables, ABNF, security prose,
   and examples in their context. Check the errata of
   [RFC 7643](https://www.rfc-editor.org/errata/rfc7643),
   [RFC 7644](https://www.rfc-editor.org/errata/rfc7644), and any extension
   involved. Apply `Verified` errata. A `Reported` or `Held for Document Update`
   erratum or a draft cannot change the base protocol.
2. Follow standards-track updates and only the parts of normative references
   incorporated by the governing text. Use the cited version. Check base and
   extension rules together. For example, cursor behavior spans RFC 7644
   search, RFC 7643 discovery, and RFC 9865.
3. Add a newly applicable RFC to the
   [support matrix](support-matrix.md) before you rely on it. RFC 7642 is
   Informational and gives context.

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

- implement or enforce it at the boundary that owns it;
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
- record the deviation in the guide for that operation; and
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

## Record support with the change

Cite the RFC section in the PR and add a test. When a capability or a gap
changes, update its page in [RFC support](support-matrix.md) in the same PR. Track
each gap you plan to fix in an issue. Do not claim full conformance or publish
a coverage percentage.

## Existing behavior and compatibility

Existing behavior is not a reason to keep a gap. Change defaults, accepted
inputs, outputs, errors, and public APIs when the standard or the caller's
need calls for it. In the PR, cite the source and describe the old and new
behavior, the interoperability and security impact, and the affected callers.
Add regression tests, and document the migration for a breaking change.
Distinguish deliberate compatibility policy from a gap. Keep mandatory
guarantees intact on new paths.

## Change and review checklist

- Which actors, directions, clauses, updates, and errata apply?
- What activates each rule, and where does enforcement stop?
- What does the caller observe under defaults and explicit exceptions?
- Which test would fail without the change? Which fixture does it consume?
- Does the support matrix still say what works and what remains?
