# Phase 1: Confirm and record

Capability: code:test

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.

## Files

- `plans/261226-1127-close-claim-line-guard-row/reports/confirm-claim-line-guard.md` (new)

## Steps

1. Work in a linked worktree on a branch forked from the current `origin/main`.
2. Find a `ci.yml` run on `main`, commit `a2e777c867` or later, whose `cargo (workspace)` job ran its `cargo test` step.
   Run 51895787122, job 160451258686, did (Facts). If its log is gone, list the runs and take the newest that did:

   ```bash
   gh run list --workflow ci.yml --branch main -L 60 --json databaseId,headSha,createdAt,conclusion
   gh run view <run id> --json jobs -q '.jobs[] | select(.name == "cargo (workspace)")'
   git merge-base --is-ancestor a2e777c867 <run commit>
   ```

3. Run the verify command below on that job. A job that is red for another test still counts when the three lines are
   `ok`; name the red test in the report. A missing name is not a pass: criterion 1 is not met.
4. When no run has reached its tests, wait for the next one and tell the supervisor:

   ```bash
   fgos supervisor raise --kind coordination-help --ref plan:261226-1127-close-claim-line-guard-row \
     --reason "waits for a ci.yml run on main whose cargo (workspace) job reaches cargo test"
   ```

   Never count a sandboxed run or an older commit instead.
5. Write the report, at most 30 lines: the run, job and commit, the three log lines, why a CI runner cannot skip the
   command test (Facts), and one line per criterion.
6. If one of the three is red, change no code. Record it in the report, leave the row open, and raise the same way with
   `--reason "claim-line proof red: <test name>"`.

When all pass, the lead lands the branch and sets the phase and the plan `done` through `fgos backlog set`; the next
checkpoint closes the row.

## Verify

Prints three lines, each ending in `... ok`:

```bash
gh api --allow-escape-sequences "repos/{owner}/{repo}/actions/jobs/<job id>/logs" \
  | grep -aE 'a_branch_land_that_writes_a_plan_claim_line|the_plan_file_port_judges_the_plan_files|a_branch_that_writes_a_plan_claim_line'
```

No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
