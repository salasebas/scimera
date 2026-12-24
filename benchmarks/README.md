# Scimera benchmarks

The `scim` benchmark measures Scimera's filter, validation, and PATCH
workloads. The `filter_comparison` benchmark compares filter parsing with
[scim_v2](https://crates.io/crates/scim_v2).

## Results

Scimera parsed all 15 tested filters faster than `scim_v2` 1.0.0, by 1.5 to 30
times. The table shows median times per parse.

| Filter | Scimera | scim_v2 | Ratio |
|---|---:|---:|---:|
| Username lookup | 263 ns | 4,009 ns | 15.3 |
| Compound filter with a value path | 829 ns | 8,414 ns | 10.1 |
| 32-term `or` chain | 7,036 ns | 10,353 ns | 1.5 |
| 4 KiB string literal | 3,331 ns | 6,878 ns | 2.1 |
| Unterminated string, rejected | 120 ns | 3,658 ns | 30.4 |

Read these limits before you use the numbers:

- They come from one run on December 23, 2026, on an Apple M5 Pro with rustc
  1.100.1. Scimera was at commit `a65d79d`. The machine was running other
  programs.
- They compare two public APIs as published. They do not show which parser
  algorithm is faster.
- Each median is under 11 µs. In Scimera, parsing is about 32% of the time for
  parsing and evaluating the compound filter.
- The libraries accept different filters. By default, `scim_v2` accepts longer
  chains and deeper nesting than Scimera
  ([#121](https://github.com/salasebas/scimera/issues/121)).

The [full results](https://github.com/salasebas/scimera/issues/85#issuecomment-8019621612)
include every input, the ranges, the profile, and the differences in accepted
syntax.

## Run the benchmarks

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
