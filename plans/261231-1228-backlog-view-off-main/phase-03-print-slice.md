# Prove the print end to end, thin

Capability: `code:implement`. Decisions D1, D3. Criteria 4, 6 and 9 of [plan.md](plan.md). This is the unproven part of the design, so it runs in the first wave: it prints the index and
the archive moves, from what the record holds today, and is reachable only from its tests until phase 8.

## Inputs

- `apps/fgos/src/wiring/land.rs` `run_land` and `packages/land/rust/src/land.rs`: the branch land, `squash`, the overlap check.
- `packages/git/rust/src/worktree.rs`: `create_worktree`, `remove_worktree`; `apps/fgos/src/wiring/worktree.rs`.
- `packages/work-item/rust/src/render/index.rs`: `render_index`, `same_index`.
- `apps/fgos/src/wiring/identity_log.rs`: `read_to` (the record positions, per writer).

## Files it may write

The footprint of phase 3 in `plan.md`.

## Steps

1. Declare a lock `work-item-print` in the lock registry, with a rank between `attempt` (15) and `merge-slot` (20), because it is held across the land. A second print answers `busy` and does nothing. Never hold the merge slot while rendering.
2. Fetch, make a private worktree on `backlog-print/<machine>` from origin's tip, render there, commit, land the branch with `squash`, remove the worktree and branch. At the start, discard a worktree and branch a dead run left (the print
   lock is ours, so nobody uses them): add to the worktree door a discard that accepts only a registered linked worktree on a branch under `backlog-print/`, whatever its state, and refuses every other branch.
3. The marker is one comment line in `plans/backlog.md`: print time in UTC and the positions as `writer:last` pairs, sorted. Read it from origin's tip. Positions that do not cover the marker's: answer `skipped: older-record`. No marker, or an unreadable one, means a first print: nobody is newer, and nothing on main counts as written by a print.
4. Content equal apart from the marker line: answer `nothing-to-print`, no commit.
5. Consent: `run_land` takes its consent from the caller (every caller today passes the merge consent, unchanged); the print passes the fixed check of Approach 5. No second land wiring. Test it with a foreign path, a deleted row with no archive twin and a twin with another id: each is refused and nothing lands. Test that a print with archive moves lands and files no question.
6. A land refused because the trunk moved on the same paths is dropped, not retried: the next print does it. Any other refusal is the answer.
7. Tests on real git with two clones and an origin: stop the process after the worktree, after the render, after the commit and during the land, and each time compare `git status --porcelain` of the main checkout before and after, then
   run another land **by a different writer, and another print**; an older record; a branch that edits `plan.md` and `DISCUSSION.md` lands after a print.
8. Measure the merge-slot hold on fg-server while other sessions work: five prints into a scratch origin with a full copy of the repository, each next to the hold of the latest real branch lands. Write both to `reports/print-slot-hold.md`. A median over 15 seconds goes to the lead before phase 8:
   criterion 14 is then in doubt.

## Verify

```bash
cargo test -p fgos --test backlog_print
cargo test -p fgos-git worktree
cargo test -p fgos-holder-lock
fgos coding test run --base <branch point>
```

Pass: `stopped_at`, `older_record` and `authored_files` tests ran and are green, and the report has the five numbers.

## Rollback

Revert the phase's commits; no command reaches the code.
