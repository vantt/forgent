# Phase 06 — Owner machine on coordination events

Discussion task T5 (§7 `#task-event-owner`), design §6 component 5; decisions D1, D3. Criterion 6.

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V7-V12, proposal P5.
- `packages/supervision/rust/src/queue.rs` (`payload`, `from_payload`, `unhandled`),
  `packages/supervision/rust/src/supervisor.rs` (`successor`, `queue`, `done`).
- `apps/fgos/src/wiring/supervision.rs` (raise, queue, done, wake), `docs/platform/questions/spec.md` (asker machine
  filter it already requires).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `RaisedEvent` gains optional `ownerMachine`; `payload`/`from_payload` carry it. At raise it is set to the machine
   of the session or plan the event's ref names (a plan's claim host, a session's Identity machine), else the
   raising machine. An event read without the field is owned by the machine whose mirror ref
   (`refs/fgos/events/<machine-id>`) carried it.
2. Effective owner at read: when the event's ref has a claim, the claim's current host wins, so a takeover moves the
   event with it; otherwise `ownerMachine`.
3. `supervisor queue` lists this machine's events; `supervisor done` counts only this machine's unhandled events; `handled` refuses closing another machine's event
   (`event-other-machine`).
4. `supervisor::Asker` gains `machine`, filled by `StoreAskers` (`apps/fgos/src/wiring/supervision.rs`) from the
   question's asker record; `successor()` and the `question-answered` handling return none for a question whose
   asker's machine is another machine (questions spec lines on the asker filter).
5. Tests: two machines' events in one queue, each supervisor sees and waits only for its own; a takeover moves a
   plan's events; an answered question of another machine's asker produces no successor here.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit; events written with `ownerMachine` stay readable by the old code (unknown field ignored).
