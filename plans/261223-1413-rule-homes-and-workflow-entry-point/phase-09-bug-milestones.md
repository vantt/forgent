# Phase 9: The milestones of a bug

Parked: waits for plan 261222-1720-keeper-opens-the-discover-case, which builds the door that opens a case for an item; lifts: 261222-1720-keeper-opens-the-discover-case

Capability: code:implement

## Inputs

- Discussion §6 "Loại việc là dữ liệu", D3, D4, and §3 rows 15, 17, 21.
- What plan `261222-1720` landed: `workflow start --item`, `apps/fgos/src/wiring/item_discovery.rs`, `maxRounds` on a case runner
  in `records.rs`.
- `normalize_decision_variants` in `definition/guide.rs`; `route_points` in `projection.rs`; the gate lookup in `runtime.rs`;
  `route_kind_of` in `admission/rules.rs`, which reads the route points.

## Files it may write

The footprint of phase 9 in `plan.md`. `domains/coding/compiled.json` is rebuilt in phase 10.

## Steps

1. A case opened for an item records the item's work type in its start event. A case without one reads as today.
2. In one function, give a decision's row for a work type: the variant when the decision has one for it, else the row itself.
   `route_points` and the gate lookup in `runtime.rs` use it, so admission follows. It is a lookup by key; no product code
   names a work type. Test with a sample workflow and an invented work type.
3. `shape.yaml`: milestone `cause-proven`, activity `investigate-cause` (the existing task-spec), and on the first decision a
   variant `bug` that points to it. A discussion that already carries a cause report counts as having reached it: say so in
   the milestone's evidence.
4. `investigate.yaml`: `maxRounds: 3`. Generalize the item conductor so that the verdict decides `settled` or `open` as data of
   the result, not by the name of a workflow. `rooted` with one evident fix is `settled`; everything else is `open`, with
   the evidence and what is missing. Update `investigate-cause.md` accordingly: the host closes no row and asks no question.
5. `shape-plan.md`: a discussion with a cause report gives the plan an acceptance criterion made of the reproduction, red
   before the fix and green after. `implement-item.md`: run it before and after, and show both results.
6. Tests: a bug item yields a record that needs `coding:investigate`; each verdict gives its discussion; a failed run writes
   nothing and is continued. Extend the tests that own `discover`'s behaviour. Update the workflow spec.

## Verify

`cargo test -p fgos-workflow`, `cargo test -p fgos --test all workflow_verbs`, then `fgos coding test run --base <branch point>`.
Green except rendered copies and `compiled.json`. `git diff <base> -- packages/workflow/rust/src apps/fgos/src` adds no `"bug"`.

## Rollback

Revert the phase commit.
