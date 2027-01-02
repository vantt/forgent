# Every decision and widen reads the record

Capability: `code:implement`. Discussion section 3, rows 8 and 10. Criterion 3 of [plan.md](plan.md).

## Inputs

- Readers of a status from a file: `head_relay.rs` (`frontmatter_status`, `plan_text_of_head`, `plans_of_planner`, the row file lookup near `plans/backlog`), `head_session/start.rs` (`workflow_of`), `resource_check.rs` (`read_portfolio`), `supervision.rs` (every
  `read_plan` not followed by `plan_on_record`, and the `list_tree` of `plans/backlog/`), `packages/supervision/rust/src/discussion_source.rs` (`frontmatter_status`).
- In the coding pack: `plan/rules.rs` `done_backlog_rows` (refuses a plan whose source row is closed) and `authority/rows.rs` (an `exceptions` line must cite an existing row).
- `supervision/tidy.rs`: the keeper step that closes the cases of done plans, the model for the repeat of a close.
- Widens: `unit_run_host/host.rs` `plan_effective_footprint` (what a unit run may write), `packages/supervision/rust/src/pending.rs` (`PendingStore`), `run_widen` and `run_withdraw` in `supervision.rs`, the widen step of `render` in `backlog_checkpoint.rs`, `effective_footprint` and `text_with_pending` in the supervision crate's `portfolio.rs`.
- The door functions of phase 4.

## Files it may write

The footprint of phase 5 in `plan.md`. `backlog_host.rs`, `backlog_door.rs`, `portfolio.rs` of the wiring and `head_claim.rs` belong to phase 6 in this wave.

## Steps

1. List every reader first: `rg` for `frontmatter_status`, `read_plan(`, `.status ==`, `plans/backlog` in `apps/fgos/src`, `packages`, `domains` and `scripts`. Write the list with a verdict per line (decides, or only shows) to `reports/status-readers.md`.
2. Move each one that decides to the record through `plan_on_record` or the view. The text of a file is still read for what only the author writes (`source`, `keepOpen`, `lane`, `footprint`, `domain`).
3. The two readers of the coding pack ask the host, through `plan/port.rs` and the caller in `authority/verb.rs`. The keeper repeats the close of a `done` plan that left rows open (phase 4 lists them), one row at a time, so a row that cannot close (`paused`, `blocked`, `awaiting-human`) stops no other; that row is raised once to the supervisor with its status.
4. A head opened on a row takes the row from the record. When no file exists on this machine its opening names `fgos backlog show <id>` as what to read, not a path.
5. `supervisor widen` and `--withdraw` write facts through the door; the effective footprint is `plan.md` plus the live widens of the record, on every machine. `widen_refusal` stays the one judge, now asked only at the widen.
6. Delete `PendingStore` for widens, the checkpoint's widen step and `text_with_pending`. A widen still waiting in `.fgos/runtime/pending-widens/` is recorded once by the first `supervisor widen` or `footprint` that finds it, then its file is removed.
7. Test `wrong_statuses_in_files`: a portfolio where every file states a wrong status; claims, `supervisor plans`, admission, `resource-check --portfolio`, a head start, the plan check and a planner's name lookup answer as with right files. Test a widen made on one machine that a unit run on the other machine may write, and the keeper's repeat of a close.

## Verify

```bash
cargo test -p fgos-supervision
cargo test -p fgos --test supervision_verbs
cargo test -p fgos --test all head_relay
cargo test -p fgos-coding --test all
fgos coding test run --base <branch point>
```

Pass: all green, and every "decides" line of the report names the commit or test that moved it.

## Rollback

Revert the phase's commits on the plan branch.
