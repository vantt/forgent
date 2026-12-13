# Phase 4: Keep a passed worker's work when its commit fails

Parked: steps 2-4 are on branch .../p04 (cd219f32f8, ea86fb0f50); the step 5 transient-retry test (criterion 6 core) needs packages/execution/engine/src/unit_run/host.rs (a Host port for the commit, wrapped by the test Host), and fgos supervisor widen --phase 4 --path packages/execution/engine/src/unit_run/host.rs --criterion 6 failed twice with git-timeout; lifts: supervisor

Status: ready. Capability: code:implement. Criteria: 6 (core), 7 (debt-ok).

## Inputs
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` RUL86 (commit-only resume) and RUL93.
- `packages/execution/engine/src/unit_run/run.rs`: `commit_round` and its caller (~:2005-2030),
  `settle_commit_operation` (~:2416), `commit_pending` (~:760), `finish_pending_commit` (~:2077),
  `infrastructure_reason_of` (~:2826), `attempt_suffix` and `Next` (the seat's next attempt).
- `packages/execution/engine/src/unit_run/git_port.rs` (the commit port and its `nativeCause` values), read only.
- `packages/execution/engine/tests/unit_run.rs`: existing commit-failure and resume tests.
- Evidence of the four lost runs (2026-11-27): three `hook-refused` by the pre-commit plan-contract check on a legacy
  plan the worker touched, one `git-error` (`.fgos/assignments/unit-run-1795770763720-357ec2ed`,
  `unit-run-1795798989515-cd4cdcf7`, `unit-run-1795800239976-62e64289`, `unit-run-1795809750147-7d275094`).

## Footprint
- `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`

## Steps
1. Impact: `commit_round`, `settle_commit_operation`, `finish_pending_commit` (GitNexus when full; `rg` cross-check).
2. Transient retry: when the producer attempt passed and the commit fails with a transient cause (the git port's lock
   contention or timeout causes; list them from `git_port.rs`, never a refusing hook, `committed-set-mismatch` or
   `work-missing`), retry the commit round inside the run at most twice, 1 s then 4 s apart; record each try on the
   attempt (`commit.retries`). On success the unit passes as if the first try had.
3. Hook refusal keeps the work: confirm by test that a `hook-refused` commit leaves the agent's in-scope writes in the
   worktree (nothing restores them); set the result's `message` to the hook's first error lines (bounded, as untrusted
   text) plus the resume argv `fgos run --resume <unitRunId>`; the reason stays `commit-failed:hook-refused`.
4. Debt-ok (criterion 7): give a `hook-refused` round one feedback attempt of the same producer seat through the seat's
   existing next-attempt path, with the hook's text in the brief as quoted untrusted data and the same writes; commit
   its result through the same commit round; never more than one per round. If the next-attempt path cannot carry a
   brief addition without a new mechanism, stop at step 3 and record the remainder for the closing report's named
   debt.
5. Tests in `packages/execution/engine/tests/unit_run.rs` (extend the owning commit tests; a new title says what no
   test proves today):
   - `a_passed_round_whose_commit_hits_a_transient_git_error_is_committed_by_a_retry_and_passes`.
   - `a_hook_refused_commit_keeps_the_writes_and_names_the_hook_lines_and_the_resume`.
   - for step 4, `a_hook_refused_round_gets_one_feedback_attempt_then_fails` (only if step 4 lands).

## Verify
`cargo test -p fgos-execution-engine --test unit_run commit` passes;
`cargo clippy -p fgos-execution-engine -- -D warnings` is clean.

## Rollback
`git revert` the phase commit: a failed commit fails the unit at once, as before.
