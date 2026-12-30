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

1. Write the reproduction, changing no code. Stand in for the other machine by keeping an older ledger. Build the scene yourself, because `running_plan` first
   checkpoints when the plan already runs: land a plan that cites one open row, set it `ready`, checkpoint, copy `.fgos/cache/work-render.json`, claim it and set it
   `running`, checkpoint, put the copy back, set the plan `done`, checkpoint. The refusal comes only from the index generator, and in the plain scene the store renders the
   index: commit one valid row file the store does not hold, so the generator runs. Expect `checkpoint-row-invalid` with `drift-done-item-plan-running`. Repeat it with the
   plan `running` in both renders and phase 1 changed from `running` to `parked`. Also record what the store's index lands. Save the red output in `reports/`.
   If it is not red, change no code: find the real skip (withheld and held paths next, D1), write it in `reports/`, and correct this plan's facts first.
2. Write the tests of the hold and see them red: a `done` plan whose `plan.md` carries an uncommitted, refused edit of `lead`, beside a second plan in the same state and
   a third file that can land; a skipped row file; two `done` plans citing one row where only one `plan.md` is skipped. Cover the generator's index and the store's index.
3. Make change 1 in `render`, reusing `HeldPlan`, `door.rollback(mark)` and the loop. Match a skipped row file to its closing row by the `id` in the file
   (`item_id_at`). Hold accepted plans that share a closing row with any held plan, until nothing changes; a held plan must keep its row ids for that, because
   `judge` no longer resolves them. Do not add a second judge loop.
4. Make change 2 in `checkpoint_load`: for a ledger entry older than the trunk, take the trunk's fields and the values the record held after the last render, and
   apply the existing `unrendered_tip_fields` rule to them. `prior_field_snapshots` folds the target's whole history, as now, and gains the entry's `version` as the point
   after which it keeps values; an event chain started in the middle folds to nothing. Read the plan's and each phase's event key from that `version` (`version_of` writes
   it); a phase it does not name had no event yet. A key that is not in the accepted history switches the rule off for that target. The empty-ledger caller keeps all values.
   The "created with" rule stays limited to a target with no ledger entry. An unchanged ledgered file must still cost no trunk read
   (`checkpoint_load_makes_zero_tip_reads_for_unchanged_ledgered_items`).
5. Extend the tests that own hand edits for criterion 3: the uncommitted claim edit, and a landed edit back to a value older than the last render. Add the case of an
   event from another machine that sorts before the ledger entry's `position`.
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
