# Agent Notes

- Keep the public API small until SCIM behavior is covered by tests.
- Prefer explicit errors over panics.
- Keep security-sensitive behavior documented in `SECURITY.md`.
- Do not commit local scratch files from `plans/`, `.agents/`, `.cache/`, or
  `.tmp/`.
