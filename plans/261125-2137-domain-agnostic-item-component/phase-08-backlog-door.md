# Phase 8: The grown fgos backlog door

Status: ready. Capability: code:implement. Decisions: D27 (1)-(2), D28, criterion 1, 11, 12; A6.

## Inputs
- Phases 5-7's crate.
- `apps/fgos/src/wiring/portfolio.rs` (`BACKLOG_SUBCOMMANDS`, `add_backlog_row`, `resolve_caller`), `apps/fgos/src/routing.rs` (backlog routes), `apps/fgos/src/wiring/questions.rs` (how the host wires the question store to the Event Store and the `.fgos/cache/` view).
- `packages/host-runtime/contracts/command-manifest.json`; `apps/fgos/tests/backlog_add.rs`, `portfolio_check.rs`, `migrate_portfolio.rs`.
- plan.md "Decisions taken in planning" (view shape, render timing, `add` still lands its file, goals through the one door).

## Footprint
- `apps/fgos/**`, `packages/host-runtime/contracts/command-manifest.json`

## Steps
1. Run GitNexus `impact` upstream on `add_backlog_row`, `create_item`, `edit_item`, `generate_backlog_index`, with an `rg` cross-check over `portfolio.rs`; record the blast radius.
2. Wire the crate's `ItemLog` port to the Event Store stream `work-item` on the machine ref, and `Caller` to Identity, as `questions.rs` does; the view lives at `.fgos/cache/work-items.json` with its last sequence and folds only the tail.
3. Repoint `parse`/`format`/index generation in `portfolio.rs` to the crate's `render` and delete the moved code (L10).
4. `add`: one `created` event plus the file landed as today (prose); its facts come from the event, not the file.
5. `set <id>` (status, layer-c id, `workType`, `ceiling`, goal rank, `--reviewed`, `--active|--inactive`, `notBefore`, waits-on; never stage) and `link <id>` (`source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`, add or remove): one event each, `--base <seq>` and `--key <idem>` (generated when omitted), refusals with the contract's reason codes; no file written, no commit.
6. `show <id>` and `query <ready|order|what-if|stale-blocked|top-unblock|goal|goals>` read the view; `import <path>` imports one file's rendered fields through phase 7's classify, attributed to the caller.
7. Register the five verbs in `BACKLOG_SUBCOMMANDS`, routing and the command manifest with `touchesState` set for writes.
8. Tests in `apps/fgos/tests/backlog_door.rs`: `view_rebuilds_from_replay`, `fact_write_makes_no_commit`, `second_session_sees_write`, `stale_base_refused`, `replayed_key_refused`, `goal_list_round_trip`; extend `backlog_add.rs` for the event.

## Verify
`cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio` passes; `fgos backlog --help --json` lists the five verbs.

## Rollback
`git revert` the phase commit; events written by tests live only in test fixtures.
