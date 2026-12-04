# Phase 7: The keeper reaches the right session, the queue pages, widens stop flooding main

Capability: `code:implement`. Wave 2, after phase 1 (shared `wiring/supervision.rs`, `portfolio.rs`,
`supervision_verbs.rs`). Rows: `p-cufo443yoe` (with scan D10), `p-zhytdzq7x6`, `p-a5m3ezs4v4`.

## Inputs

- `plan.md` Outcome 7, criteria 9-10; the rows (Done when).
- `apps/fgos/src/wiring/supervision.rs` near 2644-2691 (`successor` decides wake targets in the adapter; only stderr
  goes into `keeper-door-exit-N`), near 4256-4277 (`supervisor queue` has no paging; reply-too-large), near 4329 (the
  widen door).
- `packages/supervision/rust/src/keeper.rs`, `queue.rs`, `portfolio.rs` near 608 `widened_text`.
- Spec `docs/platform/supervision/spec.md` near 78 (the keeper decides; the wiring only executes). Read only here.
- Tests: `packages/supervision/rust/tests/{keeper,queue,portfolio}.rs`, `apps/fgos/tests/supervision_verbs.rs`.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/src/queue.rs`,
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/keeper.rs`,
`packages/supervision/rust/tests/queue.rs`, `packages/supervision/rust/tests/portfolio.rs`, and its report.

## Steps

1. Move the wake-target decision into the keeper: a reference with no mailbox target resolves to the owning session
   (the lead that started the run, the shaper of the discussion) or skips with a named reason; the wiring executes.
   A refused send keeps the stdout code. Test both in `tests/keeper.rs`.
2. Page `supervisor queue` (a cursor or bounded reply the caller can follow to the end); the permission row has no
   argument limit, so no grant changes. Test a queue larger than one reply.
3. Make repeated widens of one phase cost at most one main commit. Owner answer q-neccnuzkdm (2026-12-04): B, build
   it in tier 8. Design: `fgos supervisor widen` no longer lands a plan commit per call; it records the widened paths
   (plan, phase, paths, criterion) as a pending widen, and every footprint check reads plan footprint plus pending
   widens: the land door's `land-outside-footprint` check (`packages/supervision/rust/src/land.rs`), the run door's
   `write-outside-footprint` check, and admission's overlap check (`portfolio.rs`). The phase's own land (or the next
   `fgos land --paths` of the plan directory) writes the widened footprint into `plan.md` once and clears the pending
   record, so N widens of one phase cost no main commit of their own. A test shows two widens of one phase produce no
   main commit until the phase lands and one plan edit when it does. Runs as its own unit after the first phase-7
   land (branch `tier-8-delivery/p07b`); if the run door's check lives outside the plan footprint, widen for it.
4. Record in the report the query for the main-notes hour (criterion 10) and what the widen counts say about
   under-traced footprints.
5. Carried from phase 2 (criterion 2, lead's choice of the reviewer's option A): implement
   `Definitions::status_changed_since` in the production `QueryDefinitions` of `apps/fgos/src/wiring/supervision.rs`
   as a read of `fgos.plan.status` / `fgos.discussion.status` records after the given instant, so a status commit makes
   the next idle tick full in production, not only in `tests/watcher.rs`. A wiring test in `supervision_verbs.rs`
   shows it.
6. Carried from phase 3: `run_land`'s output JSON (`apps/fgos/src/wiring/supervision.rs` near 3540) carries the land
   door's `branchDeleted` (with the deleted tip) and `branchKept` (with the reason), so a lead can recreate a deleted
   branch from the land's own answer. A wiring test shows both fields.

## Verify

`cargo test -p fgos-supervision`; `cargo test -p fgos --test supervision_verbs`. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit.
