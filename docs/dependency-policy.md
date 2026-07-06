# Dependency Policy

## Current Posture

`scim-rs` keeps runtime dependencies intentionally small and protocol-focused.
The crate is a SCIM 2.0 protocol engine, not a web server, storage layer, auth
system, queue worker, or JWT/SET delivery implementation.

The default feature set must stay empty:

```toml
default = []
```

Vendor compatibility profiles are part of the core protocol surface and are not
feature-gated.

## Feature Boundaries

The public feature flags are:

- `http`: enables HTTP-neutral helpers through the optional `http` crate only.
  Adapters still own routing, auth, tenancy, body extraction, async execution,
  queues, storage, polling, and event delivery.
- `testkit`: exposes conformance corpus case metadata for fixture runners.
- `json-schema`: exports dependency-free JSON Schema Draft 2020-12 values from
  SCIM schema metadata.

Do not add inert placeholder features. New optional integrations should be
behind explicit feature flags with documented dependency and API boundaries.

## Dependencies That Require Prior Approval

Open an explicit dependency proposal before adding or upgrading runtime
dependencies that introduce:

- web frameworks or router stacks
- async runtimes or executor integrations
- storage, database, cache, or queue clients
- JWT, SET signing/delivery, token, or auth libraries
- tenant, authorization, or directory integration layers
- parser generators or large parsing frameworks
- broad utility crates that duplicate standard library or existing local code

Dev-dependencies should also be justified when they materially increase build
time, supply-chain surface, or maintenance burden.

## Parser and Fuzzing Tooling

SCIM schema, filter, path, PATCH, and resource parsing should stay structured
and fail-closed. Prefer the existing parsers and schema-aware helpers over ad
hoc string parsing.

Property tests and fuzzing support may use dev-only tooling when it is scoped to
tests or fixtures. Parser generators and new runtime parser dependencies require
prior approval.

## Local Verification

Use these checks when changing features, optional integrations, or dependency
policy:

```bash
cargo check -p scim-rs --no-default-features
cargo check -p scim-rs --all-features
cargo tree -e features -p scim-rs --all-features
```

If `cargo-deny` is installed locally, also run:

```bash
cargo deny check
```

CI runs cargo-deny for dependency-sensitive changes and on a schedule.

## Review Checklist

- Does `default = []` remain unchanged?
- Are new integrations optional and feature-gated?
- Is the core crate still free of web framework, async runtime, storage,
  database, queue, JWT, token, auth, and parser-generator runtime dependencies?
- Are feature names and docs aligned across `Cargo.toml`, `README.md`, and
  `docs/feature-matrix.md`?
- Did local verification cover no-default and all-features builds?
