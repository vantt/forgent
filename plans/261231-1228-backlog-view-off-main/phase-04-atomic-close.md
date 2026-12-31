# Close a plan and its rows in one write

Capability: `code:implement`. Discussion section 3, row 3. Criterion 1 of [plan.md](plan.md).

## Inputs

- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `judge`, `resolve_plan_rows`, `plans_turning_done` (the rules to move, then delete here).
- `apps/fgos/src/wiring/backlog_door.rs`: `set_artifact`, `set`, `WriteOpts`; `backlog_host.rs`: `StoreItemLog::append_onto`, the `set` arm of `serve_call`.
- `apps/fgos/src/wiring/identity_log.rs`: `append_after`; the store's `Decision::Write` takes a list.
- `apps/fgos/src/wiring/portfolio.rs`: `citing_of`, `citing_plan_of_text`; `value_signals.rs`: `resolve`.
- Phase 2's widen facts.

## Files it may write

The footprint of phase 4 in `plan.md`.

## Steps

1. Log port: append a list of events under one guard that checks the base and key of every target after reading what arrived. All or none.
2. `set plan:<dir> --status done`: read `source` and `keepOpen` from `plan.md` at origin's tip (the last fetched tip when origin cannot be reached, and the answer says so), judge the rows with the rules of `resolve_plan_rows`, then append the plan's
   status, each row's `done` and the release of the claim together, and delete the claim ref on origin only after that. A ref that cannot be deleted is left to the keeper, as for a shaper today. A row already closed is skipped. A row that cannot close refuses the whole write; the refusal carries every such row, its code and the command that settles it.
3. The same command on a plan already `done` closes the cited rows still open, and answers `nothing-to-set` when there are none. A row's `done` that lost to an event of the other machine is repaired this way.
4. A stale guard retries once with a fresh view; a retry with the same `--key` after a timeout answers the first result.
5. `citing_of` lays the recorded status of plans and discussions over what the files say; the file's status counts only for an artifact the record does not know. A single row's `done` keeps its `plan-closed` condition, now read from the record.
6. The checkpoint no longer judges or closes: delete `judge`, `resolve_row` and what only they use, with their tests; name in the commit the door test that now owns each behaviour.
7. Give phase 5 the door functions: record a widen, withdraw paths, list the live widens of a plan, and list the rows a `done` plan left open.
8. Tests named `close_plan_*`: all closed; one refused and nothing written; a write by the other machine between check and append; one that arrives only after the append, then the repeat; a refused close that leaves the claim ref on origin; `keepOpen`; a file on main that still says `running`; a replayed key; run once through a head's request window.

## Verify

```bash
cargo test -p fgos --test backlog_door
cargo test -p fgos --test backlog_checkpoint
cargo test -p fgos --test all portfolio_check
fgos coding test run --base <branch point>
```

Pass: all green, at least the nine `close_plan` cases ran.

## Rollback

Revert the phase's commits on the plan branch.
