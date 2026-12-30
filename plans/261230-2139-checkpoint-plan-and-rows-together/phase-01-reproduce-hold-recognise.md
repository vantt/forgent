# Phase 1: reproduce, hold, recognise

Capability: `code:implement`. Decisions: D1, D2, D3, D4 of the discussion.

## Inputs

- `plan.md` of this directory: Facts, Approach, Acceptance criteria.
- `docs/platform/work-state/spec.md` §1a, "Render and reverse load" and "Claim ref".
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `render` (the judge loop), `judge`, `held_line`, `checkpoint_load` (the last-render match,
  `unrendered_tip_fields`, the `request.closing` loop), `prior_field_snapshots`, `checkpoint_index`.
- `apps/fgos/tests/backlog_checkpoint.rs`: `RepoScene`, `running_plan`, `two_running_plans`, `assert_skipped`,
  `a_blocked_row_holds_its_plan_back_named_in_the_warnings_and_the_checkpoint_still_lands`,
  `a_base_landed_on_trunk_after_the_last_render_is_not_reverse_loaded_but_a_hand_edit_of_it_is_still_refused`.

## Files

- `apps/fgos/src/wiring/backlog_checkpoint.rs`
- `apps/fgos/tests/backlog_checkpoint.rs`
- `docs/platform/work-state/spec.md`
- `changelog.d/261230-2139-checkpoint-plan-and-rows-together.md`
- `plans/261230-2139-checkpoint-plan-and-rows-together/reports/**`

## Steps

1. Write the reproduction, changing no code. Stand in for the other machine by keeping an older ledger: checkpoint the plan as `ready`, copy
   `.fgos/cache/work-render.json`, claim the plan and set it `running`, checkpoint, put the copy back, set the plan `done`, checkpoint. The plan cites one open
   row. Expect `checkpoint-row-invalid` with `drift-done-item-plan-running`. The refusal comes only from the index generator: if the store renders the index in
   this scene, force the generator path (a row file the store does not hold) and also record what the store path lands. Save the red output in `reports/`.
   If it is not red, change no code: find the real skip (withheld and held paths next, D1), write it in `reports/`, and correct this plan's facts first.
2. Write the test of the hold: a `done` plan whose `plan.md` carries an uncommitted, refused edit of `lead`, beside a second plan in the same state and a third
   file that can land. Cover the generator's index and the store's index, and a skipped row file. See it red.
3. Make change 1 in `render`, reusing `HeldPlan`, `door.rollback(mark)` and the loop. Match a skipped row file to its closing row by the `id` in the file
   (`item_id_at`). Do not add a second loop.
4. Make change 2 in `checkpoint_load`: for a ledger entry older than the trunk, take the trunk's fields and the record's values after the entry's position, and
   apply the existing `unrendered_tip_fields` rule to them. `prior_field_snapshots` gains the start position; its other caller passes the start of the stream.
   The "created with" rule stays limited to a target with no ledger entry. An unchanged ledgered file must still cost no trunk read
   (`checkpoint_load_makes_zero_tip_reads_for_unchanged_ledgered_items`).
5. Extend the tests that own hand edits for criterion 3: the uncommitted claim edit, and a landed edit back to a value older than the last render.
6. Update the "Render and reverse load" paragraph of the spec through the documentation write door (`fgos doc locate`, `fgos doc ticket`, `fgos doc check`), and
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
