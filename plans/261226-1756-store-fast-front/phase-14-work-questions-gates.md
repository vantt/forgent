# Phase 14: Work, questions and gates on kept state

Capability: `code:implement`. Decisions: Y3, §6.2, §6.11, criteria 1, 10.

## Inputs
- Discussion §3 "Người gọi đang chờ gì", §6.11; row `p-7a5iu2ferg` items 1 to 3.
- `Door::view`, `Door::append_all` in `apps/fgos/src/wiring/backlog_door.rs`; `fold_converging` in
  `packages/work-item/rust/src/model/view.rs`; `packages/questions/rust/src/store.rs`; `packages/human-gate/rust/src/log.rs`.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Declare the three ledgers in their owners' own contract files (`ordered`, `git`, `forever`; fields status, area, open).
2. Hand each existing fold to the store as its rule, with a version. The rule for two machines editing one item does not
   change here (`p-yq5c3ffg3c`).
3. Read lists by declared field instead of loading the ledger.
4. Write through the conditional write: everything that needs the whole record happens before the lock; under it only what
   arrived since is checked. Name the cause of holds over 10 s from the hold records and remove it if it is in this path.
5. Remove the second and third full reads around each write.

## Verify
`cargo test -p fgos-work-item -p fgos-questions -p fgos-human-gate` and `fgos coding test run --base store-fast-front/plan`.
Pass: kept state equals a fold from zero on the scratch copy; `fgos backlog show` answers p95 under 300 ms on an idle machine
(20 runs, load written beside it); `work-item-record` is held under 1 s in a test with eight writers.

## Rollback
Revert; the events are untouched and the state is rebuilt.
