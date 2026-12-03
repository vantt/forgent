# Tier 5 lead notes (input to the closing report)

Lead: head:lead-forgent-261204-0028-tier-5-0470f. Times are Asia/Saigon, 2026-12-04.

## What ran and landed

| Phase | Branch landed | Executor | Notes |
|---|---|---|---|
| 1 | p01 (`51da293ce3`) | claude | gemini quota-stopped, deepseek output-limit before; one fmt fix unit |
| 3 | p03b (`bbcf6ae51b`) | claude | edits re-applied in a fresh worktree from `reports/p03-full.patch` (inherited-edit defect, row p-2zlv4bmufu, still live in the activated release) |
| 5 | p05 | claude | one fix unit after review (6 findings) |
| 7 | p07 (`13afba10c9`) | claude | one fix unit after review; first land refused `land-abandoned-writer-mismatch` (two lands at once), retry landed |
| 4 | p04 (`946c4542f3`) | claude | deepseek ran 35 min to soft deadline with no output; claude rerun plus one fix unit |
| 2 | p02 | claude | one fix unit after review; first land refused `land-remote-diverged`, retry landed |
| 6 | p06c (pending review) | claude | steps 1, 2, 4 re-applied from `reports/p06-steps-1-2-4.patch`; step 3 widened |

## Footprint widens (all through `fgos supervisor widen`)

- Phase 5, criterion 5: `apps/fgos/src/wiring/{dispatch_decide,seat_binding,execution_routes}.rs`,
  `packages/execution/contracts/accounts/fault-classification.v1.json` (live decide callers did not pass the account
  overlay; the contract vector still said 24 h).
- Phase 6, criterion 6: `apps/fgos/src/wiring/unit_run_host/session_attempt.rs` (compile caller), `apps/fgos/src/main.rs`,
  `cli_projector.rs`, `wiring/mod.rs`, `wiring/can_i.rs` (native `can-i.decide`), `src/session-host/head-start.mjs`,
  `src/native/execution-door.mjs`, `test/session-host/head-start.test.mjs`, `wiring/execution_routes.rs`,
  `execution-routes.v1.json`, `accounts/state.rs` (head-start reaches bind and the account state through the seam).
  Phase 6 moved to wave 2 after phase 5 because of the shared route and state files.
- Phase 4, criterion 4: `packages/execution/contracts/planning/resolve.json` (the vector that relied on the removed
  mounted-only fallback is now the foreign-id refusal).
- Phase 2, criterion 2: `packages/execution/engine/src/accounts/rotation.rs` (`walk_state_of` rebuilds continuity).
- Phase 8, criterion 8: `docs/platform/runner/contracts/unit-run-result.md`.

## Review dispositions not fixed in the phase (for the closing report)

- Deferred: `packages/work-state/rust/src/work_source.rs:366` still has `.unwrap_or("coding")` (outside tier 5).
- Deferred: `apps/fgos/src/wiring/dispatch_subs/observe.rs` reads `run.json`, `unit.json`, `receipt.json` and
  `stdout.log` uncapped; p-mvmu43qscr's 5 s doctor bound holds only for the run record (outside the footprint).
- Deferred: doctor's `checks.rs:624-626` `family_of_entry` still reads an entry family without its command.
- Deferred: no direct unit test of the claim repair function (proved through settlement only).
- Accepted as is: the reset grammar now accepts minutes in the engine, so the recorded vector `resets in 5 minutes`
  changed from null to 300000.
- p-3ffeqh36dh: the original run (unit-run-1794987012087, 2026-11-18) had its worker report; its `run-error` cause was
  not reproduced on current code. The same receipt shape now settles `pass` (regression test), and an unexplained
  failure names its concrete error (`infrastructureDetail`).
- Criterion 7's `rg -n "split\(':'\)|PATH"` still prints the `env?.PATH` argument line of the probe: that is the PATH
  handed to `findExecutableOnPath`, not a hand walk.

## Environment facts met on the way

- Inside a unit sandbox and the lead sandbox, these fail on main too: `assignment_runner` end_to_end x4 and
  `the_attempt_lock_is_lent...`, `confinement_cleanup` x3, `planning run_admission_fences...`, `transport_round
  a_prepared_attempt_is_handed_over...`. The release check is the authority.
- A unit whose claim is `blocked` commits nothing; its edits stay dirty in the worktree, and a later unit there cannot
  commit them (p-2zlv4bmufu, fixed by phase 1 but not yet in the activated release).
- `decide` answered gemini while both gemini accounts were quarantined (p-aotskcx4ys, fixed by phase 5, not yet
  activated).
