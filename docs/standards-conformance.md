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

Keywords carry their [BCP 14](https://www.rfc-editor.org/info/bcp14) meaning
only in uppercase, and only when the RFC invokes it. Normative prose, schemas,
tables, ABNF, and invariants can bind without a keyword. Check their source,
actor, condition, and owner. A definition gives context, not a duty.

An optional attribute or capability can activate mandatory rules. Once the
attribute is present or the capability is selected, enforce every mandatory
rule that applies to it, including rules for parsing, validation, comparison,
processing, and privacy.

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

## Challenge the decision

Search open and closed issues and pull requests for an earlier decision on the
same question. Before you implement a behavior change, state the decision, the
RFC text behind it, and the strongest objection to it. Ask an independent
reviewer to challenge it. An agent asks another agent, on a different model
when one is available. Wait for the response before you edit the
implementation. Resolve each objection with evidence or change the decision.
Skip the challenge for trivial fixes.

## Policy by requirement level

### Mandatory requirements

For an applicable `MUST`, `MUST NOT`, `REQUIRED`, `SHALL`, `SHALL NOT`, or
binding rule without a keyword:

- enforce it at the boundary that owns it, and only for its actor, condition,
  and scope;
- offer no switch that disables it in an API that claims the behavior. A
  separate API that skips a check says so in its name;
- make invalid crate-owned states unrepresentable, or return an explicit crate
  error when the RFC requires failure;
- keep a rule mandatory when part of it lies outside the crate. Expose the
  data or control that part needs, say whether the adapter or the deployment
  owns it, and do not claim complete enforcement; and
- test the narrowest positive and negative cases that prove the boundary.
  Expect a rejection only when the rule or a documented local policy requires
  it.

### Recommendations

For an applicable `SHOULD`, `SHOULD NOT`, `RECOMMENDED`, or `NOT RECOMMENDED`:

- make the recommendation the default for crate-owned behavior;
- allow deviation only through an explicit, typed, and narrowly named policy,
  builder option, or compatibility profile;
- avoid a generic `strict` boolean that relaxes unrelated recommendations;
- document the exact recommendation, the reason for deviation, and understood
  interoperability or security consequences;
- record the deviation in the guide for that operation; and
- test both the conforming default and any supported exception.

### Optional capabilities

The project does not have to implement every `MAY` or `OPTIONAL` capability.
For one that it supports:

- expose it through an intentional API, configuration, or feature flag;
- say which parts are unsupported or partial; and
- preserve optional wire data when a processing rule requires it.

### Unspecified and application policy

`Implementation-defined`, `application-specific`, and `out of scope` leave a
decision to another boundary. Do not present a local validation or rejection
policy as an RFC requirement. Expose a typed policy or adapter hook when
callers must decide. Document crate defaults as project policy, not as
standards conformance.

## Feature-scoped conformance

Limit each claim to the tested actor, direction, operation, API, configuration,
and RFC. Name the remaining work at the adapter or deployment boundary.
A serialized payload proves its shape. Endpoint, security, and interoperability
claims require their own evidence.

## Record support with the change

[Contributing](../CONTRIBUTING.md) says how to record a capability or a gap. Do
not claim full conformance or publish a coverage percentage.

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
