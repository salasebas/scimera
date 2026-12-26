# Public API design

Start with a complete caller example. Give each operation one spelling and
return the value the caller needs next. Introduce an intermediate type when
it carries state across calls or prevents a demonstrated mistake. For example,
`scim.patch(body)?.apply(&mut user)?` keeps the configuration that parsed the
request. A builder that only assembles a DTO makes no validation guarantee.

## Placement and names

- Export each item once under `scimera::v2`. Keep specialized reasons in
  `error`. The other public modules are `http`, `security_event`, `schema_free`
  and `testkit`. Keep implementation modules and parser internals private.
- Use SCIM vocabulary and Rust naming. Borrow input unless the operation
  needs ownership. Accept request bodies as `impl AsRef<[u8]>`.
- Use named methods or typed policies for optional behavior. Mark extensible
  enums `#[non_exhaustive]` and match them exhaustively inside the crate.
- Forward feature gates through `scim-rs`. Keep integrations optional.

## Checks belong to the operation

- Put schema and limit dependent operations on `Scim` or a value it returns.
  Use that configuration throughout. Bound repeated work or explain where
  the bound was enforced. Keep transport limits in the [adapter](adapter-contract.md).
- Check untrusted input before returning it. Name exceptions `unvalidated`,
  `tolerant` or `schema_free` and provide a path back to checked operations.
  Serde decoding alone cannot establish schema validity.
- Return `Result<_, ScimError>` for fallible protocol work. Keep malformed
  input panic-free. Follow the [error model](adr/error-model.md) for output
  failures and safe wire detail.
- Enforce schema membership, mutability and disclosure at the applicable
  boundary. Keep PATCH atomic. Leave authentication, authorization, storage
  and tenant isolation to the service.

Document the caller's obligations and failure modes in rustdoc. Exercise the
public path in [integration tests](../tests) and keep runnable workflows in
[examples](../examples/README.md). Check both packages.
