# Phase 08: Keeper waits on events, not time

Discussion D1 ("waits on events, actors and persons, never on time"), §3 row 16; task §7.5. Criterion 5.

## Inputs

- `packages/supervision/rust/src/keeper.rs` (`wait_due`, `decide`, `WaitingOn.until`).
- `packages/supervision/rust/src/sources.rs` (lead `wakeAt` -> `until`, line ~42).
- `apps/fgos/src/wiring/supervision.rs` (`tend_question_defaults`, now the question-defaults keeper rule).
- `packages/work-item/contracts/backlog-item.schema.v2.json` (`notBefore`), `fgos backlog query` read verbs.
- `apps/fgos/src/wiring/scheduler.rs` (`DueSources`, phase 04).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `wait_due`, `decide`, `tend_question_defaults` and the `sources.rs` wakeAt reader.
2. `DueSources` (host adapter) lists, read-only: every scheduling record whose `waitingOn.until` is set (this covers
   lead `wakeAt`), every open question with a default deadline, every open backlog row with `notBefore`. Each entry's
   stable id is `due:<kind>:<ref>:<instant>`.
3. Keeper: `wait_due` is deleted; a wait with `until` holds its record until a `due` event with its id is in the
   queue, then the record is actionable; the question-defaults rule acts on `due` events of kind `question-deadline`
   instead of comparing the clock; a `due` event of kind `not-before` makes the row eligible (admission reads it).
   Handled `due` events are closed through the queue like any event.
4. The scheduling-record contract text says `until` is read by the scheduler, not compared by the keeper.
5. Tests: a record with `until` in the future stays held with no event and is actionable once the event exists; a
   pulse after a deadline raises exactly one `due` event and a second pulse a duplicate; the question default is
   applied on its event; a `notBefore` row raises one event at its instant.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos-scheduler`, `cargo test -p fgos --test scheduler_verbs` and
`fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit; `wait_due` returns.

- Verify (added from phase 07): one owning test that an event raised by a watcher detection (`claim-holder-stale`) and one raised by a keeper rule (`claim-taken-over`) each carry `ownerMachine`: the claim host when a claim names the subject, else the raising machine (`Queue::raise`, `packages/supervision/rust/src/queue.rs`); the title says why no existing test proves it.
