# RFC 7644 re-audit, 2026-12-23

Working evidence for issue 52. This branch is an archive. Do not merge it:
`plans/` is ignored on `main`, and tracking it broke release-plz (see PR 70).

- Audited source: `d1b7ef4e32eb55825089df399c0d4647c2933ca7`.
- Baseline: the 294 candidates in `plans/rfc7644/wayfinder-normative-baseline.md`
  at `bc1d61bbe41abf6e4afc323f47938250e6f84cae`.
- Method: eleven independent read-only auditors, one per RFC area, read the RFC
  before the code and ran probes. The controller then reproduced the main
  defects with `controller-probe.rs`.
- Superseded July report: `../wayfinder-current-behavior-audit.md`.

| Classification | Candidates |
|---|---:|
| implemented | 85 |
| partial | 73 |
| misimplemented | 26 |
| missing | 4 |
| external | 105 |
| not-applicable | 1 |

Candidate 8.2-01 appears in reports 08 and 11. It counts once, as partial.

| Report | RFC 7644 sections |
|---|---|
| [01](01.md) | 1.2-3.3.1, 3.5 intro, 3.5.1, 3.6 |
| [02](02.md) | 3.4-3.4.2.1, 3.4.2.4, 3.4.3 |
| [03](03.md) | 3.4.2.2 |
| [04](04.md) | 3.4.2.3, 3.10, 5, 7.8 |
| [05](05.md) | 3.4.2.5, 3.9 |
| [06](06.md) | 3.5.2, 3.5.2.1 |
| [07](07.md) | 3.5.2.2, 3.5.2.3 |
| [08](08.md) | 3.7-3.7.4 |
| [09](09.md) | 3.8, 3.12-3.14, 8.1 |
| [10](10.md) | 3.11, 4, 6 |
| [11](11.md) | 7.1-7.7, 8.2, errata, documentation claims |

The auditors' findings are model output checked by execution. They are not the
independent human review that `docs/rfcs/README.md` requires.
