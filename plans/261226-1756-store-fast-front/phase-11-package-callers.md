# Phase 11: Package callers move, questions and gates get their own port

Capability: `code:implement`. Decisions: Y1, §6.11 (`p-cp5ucx45gk`, `p-rh3lqhotp2`, `p-rzfmd4ggov`).

## Inputs
- `packages/supervision/rust/src/queue.rs`, `packages/choice/event-log`, `packages/work-state/rust/src/event_reader.rs`,
  `domains/coding/rust/src/authority/score.rs`, `packages/questions/rust`, `packages/human-gate/rust`,
  `apps/fgos/src/wiring/{supervision,questions,questions_hook,human_gate}.rs`; the door of phase 9.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Give the queue, the keeper's history (`KeeperHistory`), choice, score and work-state readers an open ledger from their
   program's entry; delete their own assembly, their own judgement of completeness (M1) and their retry loops (M2).
   The same for the allocator's ledger adapter when it is on main (`apps/fgos/src/wiring/allocator/`), and its test that bans
   the store in its core must name the new crates.
2. Let the questions and human-gate crates depend on `store-core` only, a kernel, which the model allows a domain crate;
   `apps/fgos` hands them the ledger.
   The coding pack's `main.rs` opens the store and hands in the declaration of its own ledger.
3. In `score.rs` use the conditional write; print the scan's verdict even when the record fails.
4. Let a missing or rewound copy of another machine warn in the queue instead of refusing (`p-kwhf2xc2mi`, `p-r2x5lpgkpv`).

## Verify
`fgos coding test run --base store-fast-front/plan` and `fgos coding authority check --all`. Pass: 0 violations; scoring while
another process appends without pause succeeds.

## Rollback
Revert; not landed before phase 12.
