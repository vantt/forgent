# Phase 1: a row can go to done when a done plan closes it

## Inputs

- `plan.md` of this directory: "Facts checked" and "The design".
- `packages/work-item/rust/src/model/transition.rs`, `vocabulary.rs` and `packages/work-item/rust/src/render/index.rs`.
- `Door::set` and `SetItem` in `apps/fgos/src/wiring/backlog_door.rs`; the `"set"` arm in `backlog_host.rs`.
- `citing_of` in `apps/fgos/src/wiring/session_write_publish.rs`; the `CitingPlan` built in `portfolio.rs` (about line 959).

## Files it may write

The footprint of phase 1 in `plan.md`. In `session_write_publish.rs` only the move of `citing_of` and what it needs to compile.

## Steps

1. Vocabulary: add `plan-closed` to `transitionConditions` and two rows, `backlog` to `done` and `todo` to `done`, both with
   that condition. Keep version 2: the change only adds.
2. Crate: add `Condition::PlanClosed` and `TransitionCtx.plan_closed: bool`, false by default. Name the condition in the
   `transition-not-allowed` text of `work-item-refusals.v1.json`.
3. Crate: add `keep_open: Vec<String>` to `CitingPlan`, and one pure function that answers the directory of a plan that
   closes a row: status `done`, the id in `source`, the id not in `keep_open`. The index render does not change.
4. Move `citing_of` to `portfolio.rs` as the one reader, make it read `keepOpen`, and point its caller there. Fill
   `keep_open` in the other `CitingPlan` construction.
5. Door: add `SetItem.closed_by_plan: Option<String>`. `set` passes `plan_closed` from it, and when the caller gave no
   reason it records `closed by plan:<dir>`.
6. Host: for an item `set` whose status is `done`, fill `closed_by_plan` from the plan files of the main checkout. Read them
   for that status only. Say in the `set` and `--status` descriptions of `backlog-door.v1.json` when `done` is accepted.

## Tests

- `tests/model/transitions.rs`: the row and condition counts grow by two. `done_is_reached_only_from_delivered` becomes: `done`
  is reached from `delivered`, and from `backlog` and `todo` only when a plan closed the row; every other status is still
  refused with everything else satisfied. Nothing else there asserts less.
- `tests/render/index.rs`: the pure function over a done plan, a running plan, a kept-open row and an uncited row.
- `apps/fgos/tests/backlog_door.rs`: `set` to `done` with evidence records the status and the reason; without it the refusal
  carries `condition: plan-closed`. One case goes through the host over real plan files.

## Verify

```bash
cargo test -p fgos-work-item
cargo test -p fgos --test backlog_door --test portfolio --test backlog_add
cargo test -p fgos --test session_write_publish
node scripts/test-affected.mjs run --base <branch point>
```

Pass: all green, or red only where the branch point is red too.

## Rollback

Revert the phase's commit. Nothing else supplies the condition yet.
