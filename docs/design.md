# Design

The crate exposes protocol-versioned modules. SCIM 2.0 lives under
`scim_rs::v2`; future protocol revisions can add sibling modules without tying
crate semver to a protocol version.

Core behavior is synchronous and storage-agnostic. Operations that need server
policy, such as uniqueness checks or persistence, are represented in metadata
and errors but left to callers or adapters.
