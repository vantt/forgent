# Phase 7: Integrate, gate and release

Merges phases 1-6, runs the full gate on the combined tree, and releases once so later lands run the new door.
Capability: `code:test`.

## Inputs

- `plan.md` (acceptance criteria 1-6, Unattended run).
- The landed commits of phases 1-6 on main.

## Files it may write

- `plans/261129-0800-landing-load-dirty-main/reports/integration.md`

## Steps

1. In a linked worktree at main after phases 1-6 landed (`fgos worktree create`), run the gate:
   `fgos release check --worktree <path>` (lead). It covers `npm test` and `cargo test --workspace` (DoD question 5).
2. Run each criterion's verify command named in `plan.md` once more on the combined tree and record pass/fail per
   criterion in `reports/integration.md`. A `debt-ok` criterion 6 that is not met is recorded as named debt for the
   secretary, and the plan still closes.
3. Ask the supervisor (`fgos supervisor raise --kind coordination-help`, naming the argv) to run `fgos release run`,
   so the activated release carries the new land door and the local-source upgrade.
4. Closing report in the plan directory: the per-criterion results, and the two one-time main-checkout edits from
   `plan.md` "Cleanup" for the secretary to hand the owner as one item.

## Verify

`fgos release check --worktree <path>` passes; `reports/integration.md` lists criteria 1-5 as passed with their
command output summaries.

## Rollback

`git revert` the phase commits on main, then `fgos release run` (or `fgos release run --rollback` while the release
step is in flight).
