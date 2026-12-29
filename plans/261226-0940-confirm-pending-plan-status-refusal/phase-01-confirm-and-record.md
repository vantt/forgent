# Phase 1: Confirm and record

Capability: code:test

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- `domains/coding/rust/tests/plan_check.rs` and `packages/land/rust/tests/land.rs`: the two owning tests.
- `packages/supervision/rust/src/plan_guard.rs` and `running_plans` with its callers in `apps/fgos/src/wiring/land.rs`:
  every status a land reads, for criterion 2 and the limit in Beyond the rule.

## Files

- `plans/261226-0940-confirm-pending-plan-status-refusal/reports/confirm-pending-plan-status-refusal.md` (new)

## Steps

1. Work in a linked worktree on a branch forked from the current `origin/main`.
2. Run the verify commands below on that tree.
3. Check that each owning test ran and passed by name: a renamed or removed test is not a pass. When one is gone, name
   the test that now proves the behaviour, or report the criterion as not met.
4. Live check, in a temporary directory outside the repository: write `plans/ak/plan.md` with a frontmatter of `title`
   and `status: pending`, run `cargo run -q -p fgos-coding -- plan check <that dir>` from the worktree (never plain
   `fgos`, which is the installed release), change the word to `draft`, run it again. Keep both answers and exit codes.
5. Write the report, at most 30 lines: the commit tested, each command with its result line, one line per criterion, the
   two live answers, and for criterion 2 each status read of a land with its file and function, confirming that none
   refuses a plan for its status word.
6. If a proof is red, change no code. Record the failure in the report, leave the row open, and the lead tells the
   supervisor with `fgos supervisor raise --kind coordination-help`.

When all pass, the lead lands the branch and sets the phase and the plan `done` through `fgos backlog set`; the next
checkpoint closes the row.

## Verify

Both pass with no failed test:

```bash
ORT_LIB_LOCATION="$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')" \
  cargo test -p fgos-coding --test all plan_check
cargo test -p fgos-land --test land
```

`ORT_LIB_LOCATION` is needed only where the build fails with `undefined symbol: OrtGetApiBase`; the live check needs
it there too. No other test is
affected: the change is one report.

## Rollback

`git revert` of the land commit.
