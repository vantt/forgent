# Stop printing running facts into authored files

Capability: `code:implement`. Decision D4. Criteria 10 and 9 (its first half) of [plan.md](plan.md). It does not land alone: other readers still take the status from the file until phase 5.

## Inputs

- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `checkpoint_load` (where artifact files are rendered), `with_status_done`, `target_of`.
- `packages/work-item/rust/src/render/artifact.rs`: `render_artifact_keeping`, `artifact_fields`.
- `domains/coding/rust/src/plan/rules.rs` around the `lead`, `base` and `running` checks, and `port.rs` (how the pack reaches the host).
- `packages/supervision/rust/src/plan_guard.rs`: `CLAIM_KEYS`, the guard on claim lines. It stays.

## Files it may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Checkpoint: stop writing `lead`, `planner`, `host`, the statuses `draft`, `ready`, `running` and `open`, and the phase-table status column into `plan.md` and `DISCUSSION.md`. Until phase 8 it still writes an **end** status (`done`, `withdrawn`, `settled`, `paused`)
   when the file does not say it, once. A line already in a file is left as it is; do not rewrite old files.
2. The reverse load must not read a now-stale line of these files as a hand edit that changes the record. Test: a file that still says `lead: x` while the record names another holder imports nothing and raises no owner question.
3. Plan check: take the status, the holder and the claim's `base` of a plan from the record through the host (`fgos backlog show plan:<dir> --json`) when the record knows the plan; the file's lines count only when it does not. A plan the record calls
   `running` with no claim is an error that says so. No `lead` line is asked for. `--as ready` keeps its meaning. A host that cannot answer fails the check by name.
4. `--all` asks the host only for plans whose file states no ended status, a few at a time side by side. Do not use `fgos supervisor plans --json`: its answer is over the limit of a head's window (`reply-too-large`).
5. Update the tests that assert the old lines; say in the commit which behaviour went away.

## Verify

```bash
cargo test -p fgos-work-item render
cargo test -p fgos --test backlog_checkpoint
cargo test -p fgos-coding --test all plan_check
fgos coding test run --base <branch point>
```

Pass: all green, `record_holder` among the tests that ran.

## Rollback

Revert the phase's commits; the next checkpoint writes the lines again.
