# Issue tracker

Use GitHub Issues for tickets and specs. Before filing, check that
`gh repo view --json nameWithOwner` points to `salasebas/scimera`.
Search existing work with `gh issue list --state all --search "terms"`.
Read the body and discussion together with
`gh issue view NUMBER --json title,body,labels,comments`.

Verify claims against code and tests. Include observed and expected behavior,
evidence, scope, and acceptance checks. Follow the [triage guide](triage-labels.md).
Keep suspected vulnerabilities [private](../../SECURITY.md).

## Pull requests as a triage surface

**PRs as a request surface: no.** Exclude external PRs from issue discovery.
For an ambiguous number, try `gh pr view NUMBER` before `gh issue view NUMBER`.

## Wayfinding operations

- Give the map issue the `wayfinder:map` label. Create child issues with
  `gh issue create --parent MAP`. Use one ticket label from
  `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, or
  `wayfinder:task`. Keep triage labels off the map and its tickets.
- Record dependencies with `gh issue edit CHILD --add-blocked-by BLOCKER`.
  A ticket becomes available when all blockers have closed.
- List open, unassigned, unblocked children in map order. Replace MAP with
  the parent issue number and claim the first result with
  `gh issue edit NUMBER --add-assignee @me`.

```sh
gh api --paginate 'repos/{owner}/{repo}/issues/MAP/sub_issues' \
  --jq '.[] | select(.state == "open" and (.assignees | length) == 0 and .issue_dependencies_summary.blocked_by == 0) | [.number, .title] | @tsv'
```

Post the decision on the ticket before closing it. Add a summary and a link
under `Decisions so far` on the map.
