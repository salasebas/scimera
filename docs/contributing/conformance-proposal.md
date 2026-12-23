# Find SCIM support by operation

Proposal for [Scimera at e41cadb](https://github.com/salasebas/scimera/tree/e41cadb0a40cd9ba56eb6ae52459bd2e908aaf23),
23 December 2026. This review samples implementation paths and tests. It
changes no policy, behavior, or audit status.

Start in the [support matrix](../support-matrix.md). Give each operation a
link to the rule, a tested entry point, and the work the caller still owns.
Keep the [RFC records](../rfcs/README.md) as the only inventory of obligations.
Use the [dashboard](../rfcs/coverage.md) to answer a separate question about
how far reviewers have checked that inventory.

A caller should be able to answer "Can I persist a PATCH result after an
operation fails?" without reading an audit. The answer is no. The JSON
applier leaves the input unchanged on error. The adapter must also prevent
partial writes to storage.

## What a caller can rely on today

The following table scopes each observation to the named path. Follow the
test links for examples. The [adapter contract](../guides/adapter-and-deployment-contract.md)
covers authentication, tenant isolation, authorization, storage, and operations.

| Operation | Evidence in this revision | Limit or handoff |
| --- | --- | --- |
| Model SCIM resources | [User, Group, EnterpriseUser, and discovery types](../../src/v2/mod.rs), [JSON round trips](../../tests/serde_roundtrip.rs), and [dynamic resources](../../tests/any_resource.rs) | [RFC 7642](../rfcs/rfc7642.md) scenarios also need a provisioning service. Decoding a resource does not validate an operation. |
| Register and validate schemas | [SchemaRegistry](../../src/v2/schema/registry.rs), [validation](../../tests/validation.rs), and [extensions](../../tests/extension_registry.rs) | [RFC 7643](../rfcs/rfc7643.md) leaves open metadata conflicts, attribute identity, and reference checks. Storage enforces global uniqueness. |
| Advertise capabilities | [ServiceProviderConfig defaults](../../src/v2/schema/service_provider_config.rs#L529-L545) enable PATCH, Bulk, filtering, sorting, and ETags. [Discovery examples](../../tests/rfc_examples.rs) exercise payloads. | Check each flag against the deployed service before publishing. The default object cannot detect an absent Bulk executor. |
| Create, read, replace, or delete | [Request targets](../../tests/http_request.rs) with `http`, operation-aware [schema checks](../../src/v2/schema/validation.rs), and [errors](../../tests/error_responses.rs) | [RFC 7644](../rfcs/rfc7644.md) CRUD outcomes need separate review. The adapter resolves `/Me`, routes versions, authorizes, writes, and constructs responses. |
| Filter and search | [Parse](../../tests/filter_parser.rs), [evaluate](../../tests/filter_evaluator.rs), [map query expressions](../../tests/query_mapping.rs), and [read list or POST search inputs](../../tests/list_query.rs) | Distinguish raw query bytes from decoded pairs. Database execution and authorization belong to the caller. Full internationalized comparison remains open. |
| Select attributes and order results | [Projection](../../tests/projection.rs) checks password suppression on specific paths. [Sorting](../../tests/sorting.rs) orders local values. | State whether a registry was supplied. A projection cannot decide which attributes this principal may read. |
| Page through results | [ListResponse](../../src/v2/search/list_response.rs#L70-L103) checks counts and cursor syntax. [List tests](../../tests/list_query.rs) cover index and cursor shapes. | [RFC 9865 §2](https://www.rfc-editor.org/rfc/rfc9865.html#section-2) forbids a first-page `previousCursor`. The guard uses `start_index == Some(1)`. A cursor request can omit that index. The adapter knows page history and owns token security. |
| Apply PATCH | [JSON rollback](#worked-example) and [typed updates](../../tests/patch_typed.rs) cover different failure paths. | The adapter owns durable atomicity and concurrent writes. |
| Plan Bulk | [Bulk tests](../../tests/bulk.rs) cover dependencies, cycle rejection, limits, and response handling. | The adapter executes operations and records outcomes. Cycle rejection describes current behavior. It makes no claim about all permitted requests. |
| Handle versions and HTTP | [ETags](../../tests/etag.rs) work in core. [Conditional requests](../../tests/http_conditional.rs), [media types and headers](../../src/v2/http) use `http`. | Persist versions, select validators, and send the response in the adapter. |
| Consume decoded events | [Claims and payloads](../../tests/security_event.rs), [fixtures](../../fixtures/rfc9967), and [async metadata](../../src/v2/http/async_request.rs) with `http` for the last item | [RFC 9967](../rfcs/rfc9967.md) path and cross-event checks remain partial. Token trust, delivery, recovery, and async execution sit outside the crate. |
| Provision devices | [RFC 9944](../rfcs/rfc9944.md) has candidate records and [pending examples](../../fixtures/conformance/rfc9944_device_minimal_pending.json). | No bundled Device, EndpointApp, or related device extension schemas. The runner skips pending cases. |
| Normalize vendor payloads | [Vendor tests](../../tests/vendor_fixtures.rs) cover Entra conversions and custom JumpCloud inputs. Okta, OneLogin, and Google Workspace profiles leave inputs unchanged. | [StrictRfc](../../src/v2/compat/profile.rs) is the default. Fixtures provide no live tenant or provider approval evidence. |

[Scimera](../../Cargo.toml) enables no features by default. The
[scim-rs facade](../../crates/scim-rs/Cargo.toml) defaults to `serde` and
`scimera/default` and forwards the optional features. In both packages,
[`json-schema`](../../tests/json_schema.rs) exports tooling metadata and
[`testkit`](../../src/v2/testkit.rs) exposes corpus types. Neither enables a
server capability. Check the [runner](../../tests/conformance_corpus.rs#L58-L72)
before counting a fixture. Even a file [named pending](../../fixtures/conformance/filter_parse_pending_digit_attr_name.json)
can run because the deserialized flag controls the skip.

## Proposed matrix template

Pilot this layout in the existing matrix. Replace the corresponding summary
rows as each operation moves over. Keep stable links from the README and
[standards index](../standards-traceability.md). Retire this proposal once the
pilot has a decision. Maintaining this snapshot would create a second matrix.

| Operation and direction | Actor and condition | Entry point and feature | Result and limit | Rule and evidence |
| --- | --- | --- | --- | --- |
| Verb and wire input or output | Client or provider, required state | Public call, options, build | Observable behavior, gap, next owner | RFC section, existing card or overview, test and fixture |

Start with the operations in the specification, including absent ones. Split
rows when direction, actor, or configuration changes the answer. Say
"unassessed" when evidence is missing and "unavailable" when the operation
is known to be absent. Keep these descriptions out of the checker's
[coverage vocabulary](../rfcs/README.md#coverage-states). A test passing on
one path cannot promote an entire rule.

### Worked example

| Operation and direction | Actor and condition | Entry point and feature | Result and limit | Rule and evidence |
| --- | --- | --- | --- | --- |
| Apply an incoming PATCH | Provider, a later operation fails | `PatchApplier::apply_json`, standard registry, core | The original JSON survives a failed write to `meta.created`. The adapter must preserve stored state. | [§3.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2), [overview](../rfcs/rfc7644.md), [commit after success](../../src/v2/patch/json_applier.rs#L36-L53), [inline test data and assertion](../../tests/patch_schema_extensions.rs#L452-L489) |
| Apply an incoming PATCH | Provider, a removal finds no target | `PatchApplier::schema_free().apply_json`, core | The earlier add leaves no change. This path cannot check schema mutability. | [Same section](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.5.2), [fixture](../../fixtures/conformance/patch_rollback_after_failure.json), [runner with testkit](../../tests/conformance_corpus.rs#L218-L243) |

The RFC 7644 inventory is still `not-assessed`. Its [method](../rfcs/README.md#inventory-and-source-manifest-stages)
disallows cards at this stage. Link the overview until a reviewed process
admits a card. Keep the [existing template](../rfcs/TEMPLATE.md) for that
card. Record any gap in the affected RFC in the same change.

### Review a change

Use this block in a pilot pull request. Omit it for unrelated work.

```text
Which operation, actor, direction, feature, and option changed?
What did the caller observe before and after?
Which clauses, updates, references, and errata apply? Who checked the RFC set?
Where does the crate enforce the rule? What must the adapter or operator do?
Which test fails without this change? Which fixture runs, or why is none needed?
Which records and public claims changed? Which questions remain open?
```

## Keep the source review current

On 2026-12-23 I compared the [RFC Editor export](https://www.rfc-editor.org/errata.json)
with the [July catalog](../../scripts/check_rfc_traceability.py#L235-L334).
The [IETF working group](https://datatracker.ietf.org/wg/scim/documents/)
lists the same six published RFCs as the dashboard. Both
[7643](https://www.rfc-editor.org/info/rfc7643) and
[7644](https://www.rfc-editor.org/info/rfc7644) list 9865 and 9967 as updates.
Review affected clauses across those boundaries, including discovery.

| Record | New IDs, all Reported | Other change |
| --- | --- | --- |
| [7643](https://www.rfc-editor.org/errata/rfc7643) | [9190](https://www.rfc-editor.org/errata/eid9190), [9292](https://www.rfc-editor.org/errata/eid9292), [9293](https://www.rfc-editor.org/errata/eid9293) | [8924](https://www.rfc-editor.org/errata/eid8924) moved from Reported to Held for Document Update. The [local entry](../rfcs/rfc7643.md#source-rfc7643-069) still says Reported. |
| [7644](https://www.rfc-editor.org/errata/rfc7644) | [9309](https://www.rfc-editor.org/errata/eid9309), [9310](https://www.rfc-editor.org/errata/eid9310) | Both concern examples. |
| [9865](https://www.rfc-editor.org/errata/rfc9865) | [9171](https://www.rfc-editor.org/errata/eid9171) | The correction concerns a JSON key in an example. |

The ID sets for 7642, 9944, and 9967 matched. To repeat the comparison,
group the export by `doc-id` and compare numeric `errata_id` sets in both
directions with `RFC_ERRATA`. Compare `errata_status_code` separately against
recorded statuses. Checking IDs alone misses 8924. Apply the
[local treatment rules](../rfcs/README.md#inventory-and-source-manifest-stages)
before considering any change to attribute names such as `$ref`.

Refresh the catalog first. The [source generator](../../scripts/check_rfc_traceability.py#L374-L398)
assigns sorted errata IDs from 031 and update IDs from 071. Appending three
reports would collide with 071 and 072. Preserve every existing locator and
allocate unused IDs. Test that both updates and all errata survive.

For future reviews, show the last source check date beside the catalog link.
Keep the audited implementation commit, reviewer, and digest in the existing
record. A source refresh cannot renew implementation sign-off. Compare the
live catalog on review and before release. If the fetch fails, show the last
successful date and flag the check as incomplete. Keep ordinary CI offline.
A scheduled comparison can report differences if manual refreshes fall behind.

## What agents should read

[Codex discovers instructions](https://developers.openai.com/codex/guides/agents-md/)
along the path to the working directory. A link to an RFC record does not
automatically include its contents. The root [agent guide](../../AGENTS.md)
already points to the policy conditionally. Its check list overlaps
[Contributing](../../CONTRIBUTING.md#checks), and its standards section repeats
parts of the policy. Consolidate those instructions before splitting files.

Proposed replacement for the repeated sections, subject to a pilot:

> Run the workspace checks in CONTRIBUTING.md. For standards, parser, or
> protocol plans, include the Python suite and traceability check.
>
> Before changing or reviewing SCIM behavior, read docs/standards-conformance.md.
> Check the applicable official text, updates, errata, local decisions, and
> incorporated references. Read the relevant parts of each affected record
> alongside the implementation and tests. Keep actor, direction, condition,
> and owner explicit. Preserve existing defaults unless authorized to change them.
>
> For behavior changes, update every affected record in the same PR using
> docs/rfcs/README.md and TEMPLATE.md. Obtain human review of the RFC set.
> Check the support matrix when a public claim changes. For an audit, follow
> the full inventory and independent review procedure.

Before adopting this excerpt, move the nextest fallback and any missing
commands to Contributing. Retain the security and compatibility safeguards.
A formatting change needs no RFC inventory. A cursor change needs the base
search rules and the extension before coding. A documentation-only support
correction needs the implementation and tests behind the claim. Reading all
records only at the end risks discovering an incompatible rule after coding.

### Evidence behind the recommendation

- [SAML RS v0.11.0](https://github.com/salasebas/saml-rs/releases/tag/v0.11.0)
  and the [newer main template](https://github.com/salasebas/saml-rs/blob/93cf014bd010472e92c1ffdba4953a04976b7f9f/docs/conformance/TEMPLATE.md)
  separate actor support, partial cases, rules, library policies, and application
  duties. Borrow that reading order. SCIM operations cross RFC boundaries,
  so link back to the existing inventory instead of copying rules by flow.
- [scim2-models](https://scim2-models.readthedocs.io/en/latest/explanation/scim-contexts.html)
  distinguishes validation and serialization contexts. Name the direction
  in each row. Its Python API need not dictate Rust types.
  [Smithy](https://smithy.io/2.0/additional-specs/http-protocol-compliance-tests.html)
  scopes test cases to clients and servers. Keep that distinction in evidence
  without introducing a second fixture language.
- [X Engineering](https://blog.x.com/en/engineering/rebuilding-the-global-town-square-from-scratch)
  keeps common rules at the root and recurring procedures in skills.
  [OpenAI's account](https://openai.com/index/harness-engineering/) describes
  a short entry point into versioned documentation. An [X post by Lauren](https://x.com/poteto/status/2128595523787431957)
  proposes testing which instructions can move to executable checks. I used
  the [reproduced excerpt](https://lab.main.jp/ai/posts/agent-context-prose-audit-ablation/)
  because direct access required account verification.
- [Gloaguen et al.](https://arxiv.org/abs/2602.11988) found higher average
  inference cost without a general improvement in task success.
  [A separate study of 124 pull requests](https://arxiv.org/abs/2601.20404)
  observed lower median runtime and fewer output tokens with instructions.
  Those outcomes measure different costs. Neither study tested Scimera.

## Pilot and decision

1. Refresh the dated evidence. Keep the existing review of audit closure
   separate. The [dashboard](../rfcs/coverage.md) has candidate inventories
   for 7642, 7643, and 9944. The other three remain unassessed. None has
   completed independent review. Keep percentages unavailable.
2. Try the matrix template on PATCH and cursor pagination. Ask a reviewer
   to locate the rollback assertion and explain why a first page without
   an index needs context. Reject a row that implies durable rollback,
   counts a skipped case, or claims a complete RFC from those examples.
3. Replay the same formatting, PATCH, cursor, and errata tasks with today's
   guide and the excerpt. Use fresh sessions, the same base commit, model,
   effort, tools, and prompts. Repeat each pair in alternating order.
   Hide the variant from reviewers. Record missed obligations, false claims,
   failing checks, input and output tokens, and elapsed time per run.
   Reject any new correctness or safety miss. Prefer the shorter guide only
   if it reduces unnecessary reads without losing evidence.
4. Defer a repository skill until repeated reviews show a missed step.
   If needed, make it an explicit audit command that gathers changed sources,
   tests, and unresolved questions. Keep policy in one place. A human still
   decides which RFCs apply and whether evidence warrants promotion.
