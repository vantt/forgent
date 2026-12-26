# Phase 10: Every caller moves, the old paths go

Capability: `code:implement`. Decisions: Y1, Y2, X3, §6.7, criterion 9; rule L10 (move every caller, delete the old path).

## Inputs
- `git grep -l fgos_store -- '*.rs'` outside `packages/store`; `fgos dispatch decide --for impact-analysis --json` for the
  blast radius, cross-checked with grep; the door of phase 9.
- Callers known today: `apps/fgos/src/wiring/{identity_log,backlog_door,backlog_host,backlog_checkpoint,questions,questions_hook,human_gate,knowledge,mailbox_*,value_signals,events,init,gateway_control,session_write_publish,supervision}.rs`,
  `apps/fgos/src/invocation_doors.rs`, `packages/supervision/rust/src/queue.rs`, `packages/work-state/rust/src/event_reader.rs`,
  `packages/choice/event-log`, `domains/coding/rust/src/authority/score.rs`, `packages/execution/node-addon/src/event_store.rs`.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Check whether anything but tests and scripts calls the store part of the Node addon; if not, delete it with its tests and
   name the Rust test that owns each behaviour (discussion §3, "Chưa kết luận").
2. Move the wiring in `identity_log.rs` onto the store's door; Identity keeps its own port and its ledger stays as it is.
3. Move the remaining callers; only a reader that needs old history uses the legacy door.
4. Give the questions and human-gate crates a port of their own, wired in `apps/fgos` (`p-cp5ucx45gk`).
5. Replace the retry loop in `score.rs` with the conditional write (`p-rh3lqhotp2`, `p-rzfmd4ggov`).
6. Delete the old modules in `packages/store/rust/store/src` (open segments, rotation, checkpoints, the moved git code) and
   `event_reader.rs`. For each deleted test name its successor or the behaviour that is gone; settle the six flaky-test rows
   of §6.11 this way.
7. Add the architecture checks of criteria 9 and 15: no assembly, no lock and no SQL of the store elsewhere.
8. Try the conversion on a full clone of this repository with its events, then run the normal verbs against it.

## Verify
`fgos coding test run --base store-fast-front/plan`, `fgos coding authority check --all` (0 violations) and
`cargo run --release -p fgos-store --example split-parity -- <copy>`. Pass: no new red and identical reads. Then land point two.

## Rollback
Before landing, revert. After it: `fgos events export --format open-log`, then the previous release.
