# Phase 6: The watcher applies due question defaults

Waits on owner question 2 (`reports/question-2.json`). Serves acceptance criterion 8. Starts after phases 2 (the last
writer of `apps/fgos/src/wiring/supervision.rs` before it) and 3 (the use case) have landed.

## Inputs

- `plan.md` (criterion 8); phase 3's use case `apply_due_defaults` and fold (`packages/questions/rust/src/usecase.rs`,
  `store.rs`); `docs/platform/questions/spec.md` after phase 3.
- `apps/fgos/src/wiring/supervision.rs`: the full-tick path (`tick_needs_tending`, `tend_heads`), the keeper port
  `answered(question)` (the lifter of a parked phase), `StoreOwnerInput`.
- `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`.

## Files this phase may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/watcher.yaml`,
`core/config-schema/watcher.schema.yaml`, `docs/platform/supervision/spec.md`.

## Steps

1. Config: `watcher.questionDefaultAfterMinutes` (integer minutes, minimum 0, standard 120; 0 turns the step off
   entirely, own deadlines included), with `@fgos:doc` and an `@fgos:why` naming owner question 2.
2. Wiring: on every full tick (the same places `tend_heads` runs, so an idle-mode tick does not write), call
   `apply_due_defaults` with this machine's Identity id, now, and the key; a failure raises one keeper event with its
   code and never stops the tick. Record nothing else.
3. Keeper: `answered(question)` returns true for `Defaulted` as for `Answered` and `Acked`, so a parked phase whose
   lifter is a defaulted question is landed back to `ready` by the supervisor as for an answered one.
4. Tests in `apps/fgos/tests/supervision_verbs.rs`: a due question gets one `defaulted` record across two ticks; a
   `boundary` question and a key of 0 get none; a parked phase with a defaulted lifter is reported liftable.
5. Docs: `docs/platform/supervision/spec.md` section 1.2 (the tick step and the lifter rule; boundary with Questions in
   the questions spec section 9 stays: the questions door owns the record, the watcher only calls it).
6. Run the land-ready close step; commit.

## Verify

`cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-config`, `cargo test -p fgos-questions` pass. Land
with `fgos land <branch>`.

## Rollback

Revert the land commit, or set `watcher.questionDefaultAfterMinutes: 0`. Records already written stay (L1); a later
owner answer supersedes each.
