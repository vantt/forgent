# Phase 1: Prove and document tune --dir

## Inputs

- Backlog row `p-y73mdm6bb5`; `apps/fgos/src/invocation_doors.rs` (`project_root` honors `--dir`); `apps/fgos/src/routing.rs` (cage refuses `--dir`).

## Files this phase may write

The footprint of the plan table, row 1, and `plans/261221-0920-watcher-tune-dir-outside-cage/**`.

## Steps

1. Extend the owning test with a call from outside the project that passes `--dir`.
2. Add a `--dir` example for `tune` in the command manifest.
3. Add the outside-cage / inside-cage line to `core/watcher/README.md` and the `tune` row of the supervision spec.
4. Fix phase 08 of `261220-1401-orchestration-reacts-faster` so it does not tell a lead to use `tune --dir` inside a cage.
5. Add the changelog fragment.

## Verify

`cargo test -p fgos --test supervision_verbs a_tuned_watcher_setting`, then `fgos coding plan check` on this plan.

## Rollback

Revert the land commit.
