# Integration: landing-load-dirty-main

Full gate: `fgos release check --worktree forgent-worktrees/261129-0800-landing-load-dirty-main-p07-gate2`, ticket
`c-243624-1795939783769`, tip `3b3b55e744` (main with every phase landed), 2026-11-29 08:09-08:44 UTC.
Result `green: true`: `npm test -- --test-concurrency=6` exit 0, `cargo test --workspace` exit 0. Log:
`.fgos/runtime/head-tickets/lead-forgent-261129-0800-landin-73b87/c-243624-1795939783769.log`.

Two earlier gates were red and are fixed:
- `c-227000` (tip `c0d1a18aa5`): `npm test` timed out while several leads' full gates ran at once (two other leads' gates
  timed out the same afternoon; one died on `ld` bus errors). `cargo test` failed in
  `apps/fgctl/tests/git_wal_activation_gate.rs`: `controller_publication_and_idempotent_paths_enforce_wal_and_keep_the_fence`
  expected `fgctl init --from <new local build>` to succeed after a local upgrade. Phase 5 (D5) keeps the pin on a
  local upgrade, so init now refuses `pin-mismatch` by design. The second failure,
  `the_shell_that_launched_the_upgrade_does_not_block_it`, was a process that became unreadable between the test's
  scan and its upgrade (machine state); it passed in both later runs.
- `c-235171` (tip `1ef1910935`): the first test adaptation ran `init` against the pinned non-WAL release, so no fence
  tombstone was written. Fixed in `3b3b55e744`: init activates the WAL release with `--override-pin`, the documented
  path when the pin names another release, and the test asserts the pin stays byte-identical. Run outside the
  sandbox (where the process scan is available and the fence loop executes): 3 of 3 pass.

## Per criterion (from the green gate)

| # | Mark | Verify | Result in `c-243624` |
|---|---|---|---|
| 1 | core | `cargo test -p fgos-supervision --test land`; `cargo test -p fgos-git --test land_crash_matrix` | supervision `land`: 104 passed; git `land_crash_matrix`: 15 passed, 2 ignored (pre-existing ignores) |
| 2 | core | `cargo test -p fgos-git --test incidents --test land_push_catch_up`; `cargo test -p fgos-supervision --test land` | `incidents`: 17 passed; `land_push_catch_up`: 26 passed; supervision `land`: 104 passed |
| 3 | core | `cargo test -p fgos-supervision --test land` | 104 passed, including `a_land_frees_finished_candidates_of_dead_writers_and_keeps_a_live_writers` (delivered, abandoned, own-writer and live-writer chains). Per-chain causes: [f18-retained-land-chains.md](f18-retained-land-chains.md) |
| 4 | core | `cargo test -p fgos-git --test land_push_catch_up` | 26 passed (F11 reproduction failed on the base tree with `checkout-recovery-required`, passes after) |
| 5 | core | `cargo test -p fgos-distribution`; `cargo test -p fgctl --test cli_surface` | `pin_drift`: 4 passed (end-to-end local upgrade leaves the pin byte-identical, also when absent); `cli_surface`: 10 passed; `git_wal_activation_gate`: 3 passed |
| 6 | debt-ok | `node --test test/scripts/test-select-mutate.test.mjs` | inside `npm test`, exit 0; also run by the phase 6 land gate (`--test`), and by the lead outside the sandbox: 31 of 31 |

All six criteria pass; criterion 6 is met (no debt).
