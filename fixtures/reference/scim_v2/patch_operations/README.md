# scim_v2 PATCH Operation Fixtures

These fixtures were audited against `scim_v2` version 0.4.0 test data and are
kept as reference coverage for SCIM PATCH semantics in `scimera`.

`operations_01.json` through `operations_10.json` cover all ten PATCH fixtures
from that source version. Canonical JSON comparison matches the upstream
fixtures; files 05 through 09 are locally reformatted only. Tests exercise all
ten against explicit JSON resources and exercise the applicable operations
through typed `User` and `Group` paths. This is fixture and semantic evidence,
not a claim of exact public API parity with `scim_v2`.

Original project: <https://github.com/ShiftControl-io/scim-v2-rust>  
Original license: MIT  
Original copyright: Copyright (c) [2024] [Shift Control Pte. Ltd.]

See `THIRD_PARTY_NOTICES.md` for the MIT license text.
