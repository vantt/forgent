# Prove the print end to end, thin

Capability: `code:implement`. Decisions D1, D3. Criteria 4, 6 and 9 of [plan.md](plan.md). This is the unproven part of the design, so it runs in the first wave: it prints only the index, from
what the record holds today, and is reachable only from its tests until phase 8.

## Inputs

- `apps/fgos/src/wiring/land.rs` `run_land` and `packages/land/rust/src/land.rs`: the branch land, `squash`, the overlap check.
- `packages/git/rust/src/worktree.rs`: `create_worktree`, `remove_worktree`; `apps/fgos/src/wiring/worktree.rs`.
- `packages/work-item/rust/src/render/index.rs`: `render_index`, `same_index`.
- `apps/fgos/src/wiring/identity_log.rs`: `read_to` (the record positions, per writer).

## Files it may write

The footprint of phase 3 in `plan.md`.

## Steps

1. `backlog_print.rs`: take a machine-wide "one print of this project" lock from the existing registry of locks held per operation; a second print answers `busy` and does nothing. Never hold the merge slot while rendering.
2. Fetch, make a private worktree on `backlog-print/<machine>` from origin's tip, render there, commit, land the branch with `squash`, remove the worktree and branch. At the start, remove a worktree and branch a dead run left (its lock is
   free, so nobody uses them), through the worktree door only.
3. The marker is one comment line in `plans/backlog.md`: print time in UTC and the positions as `writer:last` pairs, sorted. Read it from origin's tip. Positions that do not cover the marker's: answer `skipped: older-record`. A missing or unreadable marker counts as covered.
4. Content equal apart from the marker line: answer `nothing-to-print`, no commit.
5. A land refused because the trunk moved on the same paths is dropped, not retried: the next print does it. Any other refusal is the answer.
6. Tests on real git with two clones and an origin: stop the process after the worktree, after the render, after the commit and during the land, and each time compare `git status --porcelain` of the main checkout before and after, then
   run another land; an older record; a branch that edits `plan.md` and `DISCUSSION.md` lands after a print.
7. Measure the merge-slot hold of this land on a copy of the repository, five runs, and write it to `reports/print-slot-hold.md`. If the median is over 6 seconds, stop and tell the lead: criterion 14 is then in doubt and the
   way of publishing is decided before phase 8.

## Verify

```bash
cargo test -p fgos --test backlog_print
fgos coding test run --base <branch point>
```

Pass: `stopped_at`, `older_record` and `authored_files` tests ran and are green, and the report has the five numbers.

## Rollback

Revert the phase's commits; no command reaches the code.
