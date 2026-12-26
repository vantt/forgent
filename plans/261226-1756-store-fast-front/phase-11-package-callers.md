# Phase 11: Package callers move, questions and gates get their own port

Capability: `code:implement`. Decisions: Y1, §6.11 (`p-cp5ucx45gk`, `p-rh3lqhotp2`, `p-rzfmd4ggov`).

## Inputs
- `packages/supervision/rust/src/queue.rs`, `packages/choice/event-log`, `packages/work-state/rust/src/event_reader.rs`,
  `domains/coding/rust/src/authority/score.rs`, `packages/questions/rust`, `packages/human-gate/rust`,
  `apps/fgos/src/wiring/{supervision,questions,questions_hook,human_gate}.rs`; the door of phase 9.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Move the queue, choice, score and work-state readers onto the door; delete `event_reader.rs`'s own assembly.
2. Give the questions and human-gate crates a port of their own, wired in `apps/fgos`, so neither depends on the store.
3. Replace the retry loop in `score.rs` with the conditional write; print the scan's verdict even when the record fails.
4. Let a missing or rewound copy of another machine warn in the queue instead of refusing (`p-kwhf2xc2mi`, `p-r2x5lpgkpv`).

## Verify
`fgos coding test run --base store-fast-front/plan` and `fgos coding authority check --all`. Pass: 0 violations; scoring while
another process appends without pause succeeds.

## Rollback
Revert; not landed before phase 12.
