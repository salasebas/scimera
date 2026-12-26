# Adapter and deployment contract

Scimera validates and transforms protocol data. The adapter decides who can
act on directory state and what to commit. The deployment protects the
service, its data, and its transport. See the [security policy](../SECURITY.md)
before using Scimera with real identities.

## Before lookup

1. Bound the request target, headers, query, and body before parsing.
   [Decode the request once](guides/http-and-etag.md#parse-the-target)
   and limit backend work independently of protocol limits.
2. Authenticate the caller. Allow anonymous access only under an explicit,
   bounded policy. Never fall back to anonymous access after required
   authentication fails.
3. Resolve the tenant. Authorize the operation, target, attributes, and
   query within that tenant. Apply consent and privacy rules. Stop on
   denial without revealing whether a cross-tenant target exists.
4. Inspect `Query::filter` for sensitive data on GET. If present, return
   403 with `ScimType::Sensitive` and support the same search via POST
   under [RFC 7644 §7.5.2](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.5.2).
5. Select the schema registry, resource type, policies, and limits.
   Use strict validation for untrusted input. Document equivalent checks
   if you use a tolerant or unchecked path.

Keep credentials outside resource data. Authorized create, replace, and
PATCH requests can carry `User.password` as write-only input. Never log or
echo it. Exclude secrets and internal diagnostics from errors and responses.

## Validate incoming data

Use [create or replace](../examples/create_user.rs) for request bodies.
Builders and `decode_unvalidated` return editable data. Check them with
`Scim::validate` for the intended operation. A typed User or Group can drop
unknown nested fields before validation. Use `serde_json::Value` when you
need the registry to check every submitted member.

## Serve a search

Authorize the result set before computing totals or returning a page.
Read the page and total from the same snapshot. For [cursor pagination](support/rfc9865.md),
bind the cursor to the tenant, caller and query. Recheck access on each page.
Compare the original `Query::count`, even when the service caps the page size.
An index-only service must check `Query::cursor` itself if it wants to reject
cursor requests. [Run the pagination example](../examples/search_and_pagination.rs).

## Commit and respond

Load the authorized state and validate the complete proposed resource.
Enforce uniqueness, references, and [version checks](guides/http-and-etag.md#check-a-resource-version)
in the same transaction as the write. In-memory PATCH rollback cannot undo
a storage write. In [Bulk](guides/bulk.md), each executed mutation needs
its own atomicity guarantee.

Commit the mutation, version, and a minimal audit record or outbox entry
together. An equivalent recovery mechanism must preserve every committed
mutation in the audit trail. For reads, durably record or schedule required
audit work before returning success. External delivery can happen later.

Build the response from committed IDs, metadata, location, and version.
Apply response authorization, projection, returned and write-only rules,
and privacy limits. Validate the final body and headers before serialization.

If response construction or delivery fails after commit, preserve the
mutation outcome separately from audit and response delivery status.
Return a bounded error if possible. Record failures as policy requires.
Recovery must distinguish a committed write from an operation safe to retry.

## Security events and asynchronous requests

A 202 response confirms acceptance only. For every completion or result
lookup, establish the caller, tenant, and permissions again. Never grant
access based on a `Location`, transaction ID, or job ID.

The [security event example](../examples/security_event.rs) handles decoded
claims. See [RFC 9967 support](support/rfc9967.md) for validation gaps.
Parsing cannot establish trust in a Security Event Token (SET).

- Publishers map committed outcomes to authorized recipients, minimize
  claims, and invoke protected signing and encryption as applicable.
  Persist the event and recovery state before scheduling delivery.
- Receivers invoke protected verification and any required decryption.
  Check issuer, audience, replay, authorization, and claims before acting.
  Persist the event and outcome, or the indirect delivery reference, with
  recovery state. Acknowledge only after the adapter confirms persistence.

Only a protected delivery endpoint may return the intended signed or
encrypted SET to an authenticated, authorized recipient. Keep raw tokens
and key material out of logs, diagnostics, errors, and ordinary responses.

## Deployment controls

Operate TLS, peer and proxy trust, protected key and trust-anchor storage,
and cryptographic services. Enforce quotas, rate limits, and backpressure.
Protect tenant data, backups, and logs. Set access, retention, disposal,
and recovery policies. Monitor queues and retries for push and poll delivery.

The adapter handles cache invalidation, identity migration, and federation
when applicable. Operators set cache lifetimes, approve data movement,
protect federation trust, and enforce jurisdictional privacy requirements.
