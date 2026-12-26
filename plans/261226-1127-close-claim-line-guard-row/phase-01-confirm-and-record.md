# Phase 1: Confirm and record

Capability: code:test

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- The three tests named there, `plan_file_change_at` in `apps/fgos/src/wiring/head_relay.rs`, and the `consent` closure
  in `apps/fgos/src/wiring/land.rs` that calls it.

## Files

- `plans/261226-1127-close-claim-line-guard-row/reports/confirm-claim-line-guard.md` (new)

## Steps

1. Work in a linked worktree on a branch forked from the current `origin/main`.
2. Run the verify commands below. Check that each named test ran and passed: `0 passed` with everything filtered out is
   not a pass. When one is gone, name the test that now proves the behaviour, or report the criterion as not met.
3. Find the newest `ci.yml` run on `main` whose job `cargo (workspace)` ran its `cargo test` step, and read the line of
   the command test in that job's log. When no newer run reached that step, use run 51615941604 of Facts:

   ```bash
   gh run list --workflow ci.yml --branch main -L 20
   gh api --allow-escape-sequences "repos/{owner}/{repo}/actions/jobs/<job id>/logs" | grep -a a_branch_land_that_writes_a_plan_claim_line
   ```

4. Compare that run's commit with the commit you tested, for the command test, `plan_file_change_at`, the `consent`
   closure and `packages/supervision/rust/src/plan_guard.rs`. When one changed and no newer run exists, criterion 2 waits
   for the next CI run that reaches the step: raise `fgos supervisor raise --kind coordination-help --ref
   plan:261226-1127-close-claim-line-guard-row` naming the run needed. Never count a sandboxed run instead.
5. Write the report, at most 30 lines: the commit tested, each command with its result line, the CI run, job, commit and
   log line, the result of step 4, and one line per criterion.
6. If a proof is red, change no code. Record the failure in the report, leave the row open, and tell the supervisor with
   `fgos supervisor raise --kind coordination-help`.

When all pass, the lead lands the branch and sets the phase and the plan `done` through `fgos backlog set`; the next
checkpoint closes the row.

## Verify

The two commands build different crates into one build directory, so run them one after the other. Each must report
`1 passed; 0 failed`:

```bash
cargo test -p fgos-supervision --test all a_branch_that_writes_a_plan_claim_line
ORT_LIB_LOCATION="$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')" \
  cargo test -p fgos --bin fgos the_plan_file_port_judges_the_plan_files
```

No other test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
