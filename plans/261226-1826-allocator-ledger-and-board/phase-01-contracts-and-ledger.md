# Phase 1: Contracts, ledger fold and ports

Capability: `code:implement`. Decisions: D13, D16, D17, D20, D21, D22. Criteria 20, 21, 27 (fold side).

## Inputs
- The discussion, Hand-off and §6; `packages/supervision/contracts/*.json`; `packages/supervision/rust/src/{queue,keeper}.rs`;
  `KeeperHistory` in `apps/fgos/src/wiring/supervision.rs` (how the `project` stream is read and appended).

## Files
`packages/supervision/contracts/{event-streams,allocation-ledger,board,allocation-snapshot}.v1.json`,
`packages/supervision/rust/src/{lib,ledger}.rs`, `src/allocator/{mod,snapshot,ports}.rs`, `tests/{all,ledger}.rs`,
`core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`, the two config fixtures,
`packages/component-authority/model/contracts.yaml`.

## Steps
1. Write the three contracts. Ledger events: `ledger-assigned`, `ledger-directed` (move, pause, resume), `ledger-entry` (running,
   paused, done, failed), `ledger-wait`, `ledger-wait-ended`, `ledger-hold`, `ledger-hold-ended`, each `supervision.`-prefixed. An
   entry names item, workflow id, artifact address, machine, status, reason, its run, and the claim it was written under by the
   claim's own id and epoch. An epoch alone does not name a claim: a claim taken again after a release starts at 1 again. A
   wait names both items and a condition: `on-main` or `released`. Reasons for waiting are a field of their own.
2. Write `ledger.rs`: a pure fold of those events. Drop an assignment under an older seat epoch, and a `running` or
   `paused` entry whose claim is not the present one; the seat's epoch and the present claims are arguments. `done` and `failed`
   stay valid after their claim is released: that release is how a phase ends. At most one entry of a phase is `next`, `running` or `paused`.
3. Ended entries leave the view after `supervisor.ledgerKeepHours`, never while an open wait names their item.
   The ledger is one of its own, `project:allocation`, with 7 days of history. Make the fold mergeable: the same set of events gives the
   same state in any order. The seat's present epoch, the present claims and the time of day are filters applied when reading, never
   part of the state. What outlives the 7 days: the highest seat epoch, open entries and waits, holds not released, an ended entry an
   open wait names, and the ids of ended entries, waits and holds, so a late event reopens nothing. "Latest" uses a step counter in
   the payload, not a clock. Rounds are never counted from this ledger.
4. Write the snapshot types and the seven port traits (items, phases, rooms, person, conditions, ledger, seat) in the
   allocator's own words: no type of `fgos_work_item`, `fgos_workflow` or `fgos_identity` appears in them.
5. Add the config keys with documentation: `supervisor.limits.personRunning` 3, `personWaiting` 3, `machineWaiting` 5,
   `supervisor.ledgerKeepHours` 24 (at most 144, so the view never outlives the history), `supervisor.allocator.{itemPolicy,machinePolicy,shadowItemPolicy,shadowMachinePolicy,snapshotKeepMb}`.
6. Test that the store of the previous release reads a stream holding the new types (fixture stream, `Registry` without them).

## Verify
`cargo test -p fgos-supervision ledger`, `cargo test -p fgos-config`, then `fgos coding test run --base allocator-ledger-and-board/plan`.
Pass: shuffled and repeated events give the same view; folding two overlapping halves and
merging them equals folding the whole, also after old events were pruned; rows under old epochs are absent; example documents validate.

## Rollback
Revert. Nothing writes the new events yet.
