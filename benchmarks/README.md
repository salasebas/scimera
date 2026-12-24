# Run the Scimera benchmarks

From the repository root, run the Scimera workloads with the optimized Cargo bench profile.

```sh
cargo bench --locked --manifest-path benchmarks/Cargo.toml --bench scim
```

Use one measured batch per workload to check the fixtures and run the suite.

```sh
cargo bench --locked --manifest-path benchmarks/Cargo.toml --bench scim -- --smoke
```

## Workloads

The User fixture has an ID, a username, a display name, an active flag, and
two email addresses. The compound filter checks the active flag and matches
the second email by type and domain. Filter evaluation uses the standard SCIM
schema registry and includes conversion of the typed User to JSON.

The Group fixture has an ID, a display name, and 256 members. Each member
has a distinct ID, a reference URI, and a type. User PATCH replaces the
display name. Group PATCH removes the last member by ID. Both use the typed,
schema-aware `Patch::apply`. Validation checks the resource as a PATCH result
in tolerant mode.

The benchmark checks filter matches and non-matches, validates both fixtures,
and checks the full patched resources before timing. Each workload warms up
with 32 operations and measures 512 batches of 32 operations. The result is
the total measured time divided by the number of operations, in nanoseconds.
The benchmark reuses one `Scim` and the parsed PATCH. It clones the original
resource for every PATCH iteration before starting the batch timer.
The benchmark drops each batch's results after timing and exits on operation
errors.

## Compare revisions

1. Check out the two revisions in separate worktrees. Use the same
   `benchmarks/` sources and `Cargo.lock` from that directory in both worktrees.
   If a revision predates the suite, copy those files into it. If Cargo reports
   that a lockfile needs an update, refresh it and check whether any registry
   dependencies changed before comparing results.
2. Use the same machine, Rust toolchain, Cargo bench profile, compiler flags,
   and environment for both worktrees. Run the smoke command on both
   revisions to build each binary and check the fixtures.
3. On an idle machine, alternate the full benchmark command between the
   worktrees. Run it at least five times per revision.
4. Compare the median and range of the reported `ns/op` for each workload.
   Treat differences within run-to-run variation as inconclusive. Record the
   revisions, Rust version, and hardware with the results.

Use the results for local comparisons. The suite has no pass or fail timing
thresholds.

## Compare filter parsing with scim_v2

The `filter_comparison` benchmark compares `Filter::parse` with
`str::parse::<scim_v2::filter::Filter>()`. It pins `scim_v2` 1.0.0 with only
its `filter` feature. The dependency stays out of the published crates.

```sh
cargo bench --locked --manifest-path benchmarks/Cargo.toml --bench filter_comparison
```

Add `-- --smoke` to check the inputs with one batch and one process per side.

Before timing, the benchmark converts both native trees to a shared form that
flattens chains of the same operator. It compares each tree with the expected
tree and checks that both parsers reject each invalid input. It exits when an
outcome differs from the expected one. A separate table lists valid RFC 7644
syntax that at least one parser rejects. Those inputs are not timed.

The benchmark alternates 11 processes per side. Each process times one first
parse, then warms up with 64 batches per input and measures 512 batches of
32 parses. A `first_parse` sample includes one-time setup, such as
building the `scim_v2` lexer. Each timed parse covers text through the native
tree or error. Conversion to the shared form and the drop of each batch's
results stay outside the timer. The benchmark checks every outcome and exits
on an unexpected one.

The output reports the median and range per input. The result is
`inconclusive` when the ranges overlap. It compares two public APIs, so it
cannot show which parser algorithm is faster.
