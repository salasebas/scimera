# Release Scimera

Run [the workspace checks](CONTRIBUTING.md#checks) from a clean checkout.
Compare the [errata snapshot](docs/rfcs/coverage.md#source-freshness)
with the current export and review changed support claims. Check that both
packages include the current license and the historical MIT notice.

```sh
cargo +1.88.0 check --workspace --no-default-features --locked
cargo +1.88.0 check --workspace --all-features --locked
cargo deny check
cargo package --list -p scimera
cargo package --list -p scim-rs
cargo publish --dry-run --workspace --locked
```

The [workflow](.github/workflows/release-plz.yml) serializes pushes to
`main`. The release job uses the `release` environment. Confirm publishing
access for both crates before merging a release PR. Manual dispatch only
runs the release PR job.

Review the generated versions, facade dependency, and shared changelog.
Check migration notes for breaking changes. Merge the release PR to trigger
publication. Only `scimera` creates the workspace tag and GitHub release.
Verify both packages on crates.io and check the published docs.

If publication stops midway, compare registry versions with the release
commit before retrying the failed job. Published versions cannot be replaced.
