# Phase 12 parked again: the full gate is red on main after the tier-0 fixes

## Status

Phases 10 and 8 are on main. Phase 12 (integrate) stays parked. The full gate is still red on `npm test`, and the
result does not say which tests failed.

## What ran

1. The earlier park was lifted by the tier-0 fixes: `bf71a014d1` (p09d) and `83ab494ff0`, plus the ops-blockers gate
   fixes. Main tip is `85a14521ca`.
2. Created the integration worktree `forgent-worktrees/261201-1206-...-p12b` at `85a14521ca`. The old `-p12`
   worktree could not be fast-forwarded because my shell cannot write the git dir.
3. Gate `c-2222-1796236706609` failed with `gate-lane-busy`: the machine's only gate seat stayed busy for 1800 s.
   Nothing ran.
4. Gate `c-4439-1796238517425` (19:08-19:55Z) ran with tip `85a14521ca`:
   - `npm test` exit 1;
   - `cargo test --workspace` exit 0;
   - `green: false`.

   Since then main has moved only by backlog rows, so the code under test is unchanged.

## Why I cannot narrow it

- Gate results carry exit codes only. Backlog row `p-zqhl44dv3e` already tracks this.
- In my confined shell, this plan's own files fail before any test runs:
  - `test/architecture.test.mjs`, `test/report/decision-index.test.mjs` and `test/scripts/plan-contract-check.test.mjs`
    need `FGOS_HOST_BIN` and a writable `.fgos/runtime/git-addon`;
  - with `CARGO_TARGET_DIR` moved, the first error is gone, and these two remain.

So it is not known whether any red test is in this plan's footprint.

## What lifts it

The supervisor (or anyone unconfined) gets the failing test names for tip `85a14521ca`, the same way
`/var/tmp/r/gate-c-30969-failures.txt` was made for tier-0.
- If a failure is in this plan's footprint, the lead runs a fix unit.
- If not, the owning plan fixes it and the lead reruns `fgos release check`.

## Open questions

None for the owner.
