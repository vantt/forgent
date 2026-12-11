# Record of branch `harden/t5-p01-red-proofs`

Verdict: ALREADY-ON-MAIN (tests) and ARCHIVED (report)

- Tip: `ca22e8c8450f306067188b0a61030d49bfdb73e7`
- Dates: 2026-11-06 to 2026-11-06
- Commits not on main: 9 (9 counting merge commits)

Red proofs for the execution core hardening. Six of the nine commits are patch-equivalent to commits on main. The three that are not were checked by behaviour: the config golden snapshot case `a_project_file_cannot_lower_a_capability_confinement` is in `packages/config/rust/tests/golden_snapshot.rs`, `packages/run-supervisor/rust/tests/adopt_matrix.rs` exists, and the terminal test "a launch refused before the handover leaves no attempt home and no pane" is in `test/run-supervisor/terminal-cutover.test.mjs`. Only the lead report is carried, as `report.md`.

## Commit subjects (oldest first)

- `f66cc72e0a` 2026-11-06 test(trust): an unconfined claude pane must not write the operator's claude store
- `f83fe690cf` 2026-11-06 test(config): a project file must not lower a capability's confinement; adopt decides a dead controller's pane
- `4ec72bfb2f` 2026-11-06 test(confinement): a confined worker must not read a login store the account inventory names
- `d4b67c0659` 2026-11-06 test(credentials): a login of another account is never applied, and a held home settles once its login is safe
- `98e25272bb` 2026-11-06 test(capacity): an attempt whose outcome is recorded leaves no assignment record in the provider state
- `a924d9ad4f` 2026-11-06 test(worker-session): two seats starting at once share one worker session server
- `605c46bf94` 2026-11-06 test(recover): offer no action that only reports success
- `8198d3fb2d` 2026-11-06 test(terminal): a launch refused before the handover leaves no attempt home
- `ca22e8c845` 2026-11-06 docs(reports): red proofs for the execution core hardening
