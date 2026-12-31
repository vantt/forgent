# Phase 1: reproduce and hold

Capability: `code:implement`. Decisions: D1, D2, D3, D4 of the discussion.

## Inputs

- `plan.md` of this directory: Facts, Approach, Acceptance criteria.
- `docs/platform/work-state/spec.md` §1a, "Render and reverse load" and "Claim ref".
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `render` (the judge loop), `judge`, `held_line`, `checkpoint_load` (where it skips a file,
  the `request.closing` loop), `checkpoint_index`.
- `apps/fgos/tests/backlog_checkpoint.rs`: `RepoScene`, `running_plan`, `two_running_plans`, `assert_skipped`,
  `a_blocked_row_holds_its_plan_back_named_in_the_warnings_and_the_checkpoint_still_lands`.

## Files

- `apps/fgos/src/wiring/backlog_checkpoint.rs`
- `apps/fgos/tests/backlog_checkpoint.rs`
- `docs/platform/work-state/spec.md`
- `changelog.d/261230-2139-checkpoint-plan-and-rows-together.md`
- `plans/261230-2139-checkpoint-plan-and-rows-together/reports/**`

## Steps

1. Write the reproduction, changing no code. Stand in for the other machine by keeping an older ledger. Build the scene yourself, because `running_plan` first
   checkpoints when the plan already runs: land a plan that cites one open row, set it `ready`, checkpoint, copy `.fgos/cache/work-render.json`, claim it and set it
   `running`, checkpoint, put the copy back, set the plan `done`, checkpoint. The refusal comes only from the index generator, and in the plain scene the store renders the
   index: commit one valid row file the store does not hold, so the generator runs. Expect `checkpoint-row-invalid` with `drift-done-item-plan-running`. Repeat it with the
   plan `running` in both renders and phase 1 changed from `running` to `parked`; there, after putting the ledger back, set phase 1 `done` in the store before the plan,
   because a file value equal to the store's is accepted and nothing is skipped. Also record what the store's index lands. Save the red output in `reports/`.
   Then check the withheld and held paths for the same refusal, red or not (D1), and write the result in `reports/`.
   If the reproduction is not red, change no code: find the real skip and correct this plan's facts first.
2. Write the tests of the hold and see them red: a `done` plan whose `plan.md` carries an uncommitted, refused edit of `lead`, beside a second plan in the same state and
   a third file that can land; a skipped row file; two `done` plans citing one row where only one `plan.md` is skipped; the same where the skipped plan lists
   the row under `keepOpen`; and where the first plan is held by `judge` (a cited row that does not resolve) instead of skipped. Cover the generator's index and the store's index.
3. Make change 1 in `render`, reusing `HeldPlan`, `door.rollback(mark)` and the loop. Match a skipped row file by the `id` in the file (`item_id_at`)
   against the ids each accepted plan cites and does not keep open, not against `closing`: a row already `done` is not there. Hold every accepted plan that would close a
   row in a held plan's raw `source`, until nothing changes. Keep the closing ids of every accepted plan for that, because `judge` lists a shared row under the first plan
   only. Do not add a second judge loop.
4. Update the "Render and reverse load" paragraph of the spec through the documentation write door (`fgos doc locate`, `fgos doc ticket`, `fgos doc check`), and
   add the changelog fragment (`- Fixed:`).

## Verification

```bash
cargo test -p fgos --test backlog_checkpoint
cargo test -p fgos --test all portfolio_check
cargo clippy -p fgos --all-targets
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, the tests of steps 1 and 2 were seen red on the unchanged code, and `git diff <branch point> -- apps/fgos/src/wiring/portfolio.rs` is empty.

## Rollback

Revert the phase commits. No stored format or configuration changes.
