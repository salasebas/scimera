# Keep SCIM error responses separate from diagnostics

A parser failure can come from a bad request or from corrupt stored data.
Returning the same client error for both would blame the caller for a server
fault. A diagnostic can also quote a password or a token.

[ScimError](../../src/v2/error/scim_error.rs) keeps the typed reason.
Use `error.to_error_response()` to produce the
[RFC 7644 response](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12).
See the [runnable example](../../examples/build_error.rs).

## Classify the operation

Request wrappers should preserve the cause's status and `scimType`. Failures in
existing resources, output, adapter responses or internal invariants must return
500 without a `scimType`, even when the nested cause looks like bad input.
Some [server faults still return client errors](../support/rfc7644.md#http).
Classify new reasons in the engine so every adapter gets the same result.

## Allow only safe detail

Build `public_detail()` from approved category text and safe names. Keep new
fields private until a redaction test covers them. Never send rejected values,
`Display` or the source chain. Apply the service's logging policy to diagnostics.

Serde errors can contain arbitrary text from custom serializers. Use
`RedactedJsonError` for JSON failures. It drops the message throughout the
source chain, including any expected type embedded in it. Syntax and truncated
input errors can keep line and column. Data errors drop both because serde_json
can derive them from the message.
