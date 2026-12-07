# Phase 5: Core crate: facts, transitions, stages, mapping, checks, fold

Status: ready. Capability: code:implement. Decisions: D9-D20, D35, D36, D24; A4, A6, A8; D2 of ds-aj3jnoasai.

## Inputs
- Phase 4's contracts under `packages/work-item/contracts/`.
- `packages/questions/rust/src/` (`store.rs` port, `facts.rs`, `caller.rs`, `refusal.rs`) as the pattern: pure logic behind ports, no Event Store or file system in the crate.
- `src/state/status-fsm.mjs` `TRANSITIONS` (source of §6 3.9) and `domains/coding/compiled.json` after phase 3.

## Footprint
- `packages/work-item/rust/Cargo.toml`, `packages/work-item/rust/src/lib.rs`, `packages/work-item/rust/src/model/**`, `packages/work-item/rust/tests/model/**`
- `Cargo.toml` (workspace member), `Cargo.lock`

## Steps
1. Create crate `fgos-work-item`; `lib.rs` declares `model`, `query` and `render` (the last two as empty modules phases 6 and 7 fill) and the ports `ItemLog` (append, read since sequence), `Caller`, `Registry` (layer b/c, stage lists from `compiled.json`), `Clock`.
2. `model`: the item record and its facts per the events contract; `workType`, links, goal, `ceiling` (a root stage, inclusive, D7), `notBefore`, waits-on.
3. The transition table compiled from the vocabulary JSON (`include_str!`), with each condition (holder-only from `todo` to `delivered`, reason on return from `awaiting-approval`, person-only out of `paused`, `delivered` → `done` after the last declared stage); `doing` is derived, never written.
4. Stage and step: the stage is derived from facts, never accepted as written (A4); a wait between stages belongs to the next stage (D18); `delivered` holds through Retrospective and Cleanup (D20).
5. Layer c: write-time check that the chosen c's b points at the current layer-a status; default c by position; tombstoned ids still display, flagged when the mapping drifted (§6 3.8).
6. Checks: unknown link target, `dependsOn` cycle (through `fgos-graph`), `mergedInto` existence, base version, idempotency key; each refusal uses a reason code from `work-item-refusals.v1.json`.
7. (D2) Artifact facts: plan, phase-row and discussion status with their transitions as the vocabulary lists them (a plan goes `running` only with a claim fact; `parked` needs reason and lifter), claim facts, and the check that a claim fact is written only by the door's claim path; a `ClaimRef` port (create, advance, read holder, delete) that the crate calls and never implements.
8. Fold: events → view state, deterministic; `fold_replay` test proves a view rebuilt from zero equals one folded incrementally.
9. Tests: one per transition row (artifact transitions included) and one refusal per missing edge (`transitions`), one per check.

## Verify
`cargo test -p fgos-work-item` passes, including `transitions` and `fold_replay`.

## Rollback
`git revert` the phase commit (removes the crate and its workspace entry).
