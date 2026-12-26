# Phase 1: close rules, docs and skill

Extend `packages/supervision/rust/src/moot.rs` and its host facts in `apps/fgos/src/wiring/supervision.rs`, run it in the wake door after admission, leave cleanup findings out of `supervisor queue` and `done`, and align the spec and the supervisor skill. The rules are the table in `docs/platform/supervision/spec.md`, "Events that ask nobody".

Proof: the tests named in the plan's acceptance criteria.
