# Phase 8: The grown fgos backlog door

Status: ready. Capability: code:implement. Decisions: D27 (1)-(2), D28, criterion 1, 11, 12; A6; D2 of ds-aj3jnoasai, criteria 14, 15, 16.

## Inputs
- Phases 5-7's crate.
- `apps/fgos/src/wiring/portfolio.rs` (`BACKLOG_SUBCOMMANDS`, `add_backlog_row`, `resolve_caller`), `apps/fgos/src/routing.rs` (backlog routes), `apps/fgos/src/wiring/questions.rs` (how the host wires the question store to the Event Store and the `.fgos/cache/` view).
- `packages/host-runtime/contracts/command-manifest.json`; `apps/fgos/tests/backlog_add.rs`, `portfolio_check.rs`, `migrate_portfolio.rs`.
- plan.md "Decisions taken in planning" (view shape, render timing, `add` makes no commit, artifact facts written directly, cross-machine claim, goals through the one door).
- `packages/supervision/rust/src/pending.rs` (the pending-widen store, one file per entry under the main checkout's runtime directory).
- `packages/git/rust/src/remote.rs` `push_refs` (the plain, non-force push the claim uses); `apps/fgos/src/wiring/supervision.rs` `admit` and `claim_planner` (today's claim refusals and their wording).

## Footprint
- `apps/fgos/**`, `packages/host-runtime/contracts/command-manifest.json`, `packages/supervision/rust/src/pending.rs`

## Steps
1. Run GitNexus `impact` upstream on `add_backlog_row`, `create_item`, `edit_item`, `generate_backlog_index`, with an `rg` cross-check over `portfolio.rs`; record the blast radius.
2. Wire the crate's `ItemLog` port to the Event Store stream `work-item` on the machine ref, and `Caller` to Identity, as `questions.rs` does; the view lives at `.fgos/cache/work-items.json` with its last sequence and folds only the tail.
3. Repoint `parse`/`format`/index generation in `portfolio.rs` to the crate's `render` and delete the moved code (L10).
4. `add` (D2): grow `pending.rs` with a second entry kind, a pending portfolio file (path and bytes, one file per entry, the widen's directory and naming discipline; record, list, clear; unit tests beside the widen's), never a copy of the store. Then `add` writes one `created` event; the row's file (prose) is written as a pending portfolio file in the pending store, not landed; no commit, no merge-slot wait. `show <id>` names the pending file until a land carries it.
5. `set <id>` (status, layer-c id, `workType`, `ceiling`, goal rank, `--reviewed`, `--active|--inactive`, `notBefore`, waits-on; never stage) and `link <id>` (`source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`, add or remove): one event each, `--base <seq>` and `--key <idem>` (generated when omitted), refusals with the contract's reason codes; no file written, no commit.
5a. (D2) `set plan:<dir>|plan:<dir>#phase-<id>|discussion:<ds-id> --status <s> [--reason <r> --lifts <x>]`: one artifact status event, checked by phase 5's artifact transitions; no file written, no commit.
5b. (D2) `claim plan:<dir>|discussion:<ds-id> --holder <role> [--base <sha>]`: the `ClaimRef` adapter over the Git Remote port pushes a parentless claim commit (holder, machine, time) to `refs/fgos/claims/<kind>/<id>` with a plain push; on rejection it fetches that one ref and refuses `held-other-machine:<host>` or `held-claimed:<role>`; on success it writes the `artifact claim set` event. A holder's machine advances the ref with a child commit (successor) and deletes it on `done`/`withdrawn` (`claim --release`). No session is started by the door.
6. `show <id>` and `query <ready|order|what-if|stale-blocked|top-unblock|goal|goals>` read the view; `import <path>` imports one file's rendered fields through phase 7's classify, attributed to the caller.
7. Register the six verbs (`set`, `link`, `show`, `query`, `import`, `claim`) in `BACKLOG_SUBCOMMANDS`, routing and the command manifest with `touchesState` set for writes.
8. Tests in `apps/fgos/tests/backlog_door.rs`: `view_rebuilds_from_replay`, `fact_write_makes_no_commit`, `second_session_sees_write`, `stale_base_refused`, `replayed_key_refused`, `goal_list_round_trip`, and (D2) `add_makes_no_commit` (no new commit on the repo's main, the row visible to a second session through `show`), `artifact_fact_write_makes_no_commit`, `two_machine_claims_end_with_one_holder` (two clones of one bare origin claim one plan at once through two threads: exactly one succeeds, the other is refused `held-other-machine:<host>`); extend `backlog_add.rs` for the event and the pending file.

## Verify
`cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio` passes; `fgos backlog --help --json` lists the six verbs.

## Rollback
`git revert` the phase commit; events written by tests live only in test fixtures.
