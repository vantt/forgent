# Phase 2: Rename to Store

Capability: `code:implement`. Decisions: §6.12 (owner's order, round 48).

## Inputs
- Discussion §6.12. The set of files: `git grep -l -i -E "event[-_ ]?store|eventStore"` (373 tracked files outside `plans/`
  and the changelog on 2026-12-26).
- `packages/config/rust/src/{migrate,relocate,retired,event_store}.rs`, `packages/config/contracts/migration.v1.json`.

## Files
The phase's footprint in `plan.md`. No new behaviour except the configuration move.

## Steps
1. Move `packages/event-store/rust` to `packages/store/rust/store` (crate `fgos-store`), its contracts to
   `packages/store/contracts`, and `docs/platform/event-store` to `docs/platform/store`, with `git mv`.
2. Rename the component in the authority model, the doors, the doctor rows (`store-*`), the refusal codes (`event-store-*` to
   `store-*`), modules, tests, the CI workflow file and the text of skills and documents in use.
3. Leave unchanged, and list in the allow list of step 6: `refs/fgos/events/...`, event types, the JSONL format, the commit
   author and message the git format fixes, the lock names `event-seal` and `event-append` (an old process must still meet
   the same lock), `fgos events`, and historical text (`plans/`, `docs/history`, `docs/decisions`, `docs/distillery`,
   dated entries of decision histories, `archive/`, past changelog text).
4. Configuration: `eventStore` becomes `store`. The upgrade moves the key in the project file and the global file, with the
   backup and machine check `relocate.rs` already has; a file that still holds the old key is read once, moved, and never
   read as a second source.
5. Regenerate with the command in `verify.regenerate.run`.
6. Add `test/store/old-name.test.mjs`: the grep above returns only the allow list. Add `packages/config/rust/tests/store_section.rs`
   by renaming `event_store_section.rs` and adding the move: project file, global file, both, neither, interrupted halfway.
7. Commit the moves and the mechanical rename as one commit, the configuration move as a second.

## Verify
`fgos coding test run --base store-fast-front/plan`, then `node --test test/store/old-name.test.mjs`. Pass: no new red, and an
installed old-release project upgrades with no hand edit (the test of step 6). Then land point one.

## Rollback
Revert the two commits. A project that already moved its key: restore the backup beside the file.
