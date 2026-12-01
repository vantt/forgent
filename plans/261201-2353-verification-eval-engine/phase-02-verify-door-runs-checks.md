# Phase 2: Verify door runs typed checks

Capability: `code:implement`. Wave 2, after phase 1. Acceptance criterion 2.

## Inputs

- Phase 1's `check_contract` module and fixtures.
- The door today: `packages/execution/engine/src/unit_run/verify.rs` (`classify`, `run_verify`, `outcome_of_verify`, `answer_of_verify`), `verify_unit` in `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/rust/src/loops/verify.rs` (`verify_command_of`, `verify_seat_result`), the napi bridge `packages/git/node-addon/src/execution.rs` (`verifyCommandOf`, `verifySeatResult`).
- Node callers: `src/runner/goal-check.mjs` (`runGoalCheck` → own `runCommand`), `src/runner/merge.mjs` (lines ~716, 956, 987), `src/runner/loop.mjs` (~382, 441, 912), `src/workflow/case-gate.mjs` (`capabilities.<cap>.verify`).
- `docs/platform/runner/contracts/unit-run-result.md` §5, §7 (one outcome table; "no verdict, never a pass"; the custody verify door).
- VE-D4, VE-D5, VE-D6.

## Files it may write

`packages/execution/engine/src/checks/**`, `packages/execution/engine/src/lib.rs`,
`packages/execution/engine/src/unit_run/verify.rs`, `packages/execution/engine/src/unit_run/run.rs`,
`packages/execution/engine/tests/unit_run.rs`, `packages/execution/engine/tests/checks.rs`,
`packages/execution/rust/src/loops/verify.rs`, `packages/execution/rust/tests/core_loops.rs`,
`packages/git/node-addon/src/execution.rs`, `src/runner/goal-check.mjs`, `src/runner/merge.mjs`,
`src/runner/loop.mjs`, `src/workflow/case-gate.mjs`, `test/runner/goal-check.test.mjs`, `test/runner/merge.test.mjs`,
`test/runner/loop.test.mjs`, `test/workflow/case-gate.test.mjs`,
`docs/platform/runner/contracts/unit-run-result.md`, `changelog.d/261201-2353-verify-door-runs-checks.md`.

## Steps

1. Impact first: `node .gitnexus/run.cjs impact runGoalCheck --direction upstream --repo .` and the same for `run_verify`, `verify_command_of`, `classify`. Report callers and risk; HIGH/CRITICAL is written in the report before any edit; `UNKNOWN` is confirmed with `rg`.
2. In `fgos-execution-engine`, add `checks/`: one runner per deterministic kind (`command` reuses `run_verify`'s bounded shell and custody, and reads an optional verdict JSON on stdout; `assert` reads the artifact; `trace` reads the seat transcript and the unit's `outOfScope`; `state` runs the adapter command then asserts on its JSON; `human` asks through `fgos questions ask` and reads the answer, unanswered is `inconclusive`). `judge` returns `not-applicable` with reason `judge-not-wired` until phase 5.
3. Make the door take a check list and return per-check verdicts plus one aggregate: `pass` only when every required check is `pass` or `not-applicable` with reason; any `inconclusive` or unknown on a required check is no verdict (infrastructure-like, never pass). Map aggregate onto the existing outcome table (`pass`, `findings`, `execution-failure`) so loop and settlement readers keep one table.
4. A plain verify string (unit `verify`, capability verify, `item.verify`) becomes one `command` check through the same path. Delete the separate one-command path; `verify_command_of` returns the check list.
5. Expose the door through the napi bridge; replace `runCommand` in `goal-check.mjs` with a call to it (keep `runInvariantChecks` behaviour, routed through the same door as `command` checks), and move `merge.mjs`, `loop.mjs` and `case-gate.mjs` to read the verdicts. No caller keeps a private shell runner (L10).
6. Tests: extend the owning proofs (`tests/unit_run.rs` for the verify round, new `tests/checks.rs` for kinds and aggregation, existing Node tests for callers). A retired test names its successor in the report.
7. Update `unit-run-result.md` §7 (the door now answers per-check verdicts and the aggregate) and the changelog fragment.

## Verify

`cargo test -p fgos-execution-engine --test checks --test unit_run`, `cargo test -p fgos-execution --test core_loops`,
`node --test test/runner/goal-check.test.mjs test/runner/merge.test.mjs test/runner/loop.test.mjs test/workflow/case-gate.test.mjs` all pass;
`rg -n "spawn|execSync|spawnSync" src/runner/goal-check.mjs` finds no shell runner.

## Rollback

Revert the phase merge; the one-command door returns with it. No stored data changes shape.
