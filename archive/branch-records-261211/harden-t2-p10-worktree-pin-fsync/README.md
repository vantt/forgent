# Record of branch `harden/t2-p10-worktree-pin-fsync`

Verdict: ARCHIVED (code stays reachable through a tag)

- Tip: `59a43231765f86657d916643a6fbb1d0ef8fb5b6`
- Dates: 2026-10-23 to 2026-10-23
- Commits not on main: 5 (5 counting merge commits)

A durability and speed change for worktree pins: one batch flush of a pin's ref, its directory chain and its objects instead of separate flushes, plus a power-cut trace (`scripts/git/e1-power-cut.mjs`) for the pin's flush order. Main's `packages/git/rust/src/refs.rs` and `worktree.rs` have been rewritten since (a dead writer's chain is now settled by the door that meets it), and the patch conflicts there, so it would need a fresh port and a fresh power-cut measurement, not a merge. Nothing shows the flush cost is a current problem, so it is kept as a record.

The code change is about 500 lines, over the size kept inline, so it stays on the tag `archive/harden-t2-p10-worktree-pin-fsync`. Only the lead report is copied here, as `lead-report.md`.

## Commit subjects (oldest first)

- `7f5c67806f` 2026-10-23 perf(git): flush a worktree pin's ref, directory chain and objects in one batch
- `2b7a9a7ae0` 2026-10-23 test(git): trace a worktree pin's flush order like the publication one
- `db6420e9a2` 2026-10-23 docs(git): drop the dormant label from the Land header
- `0dbf479026` 2026-10-23 docs(plan): add the lead report for the worktree pin flush change
- `59a4323176` 2026-10-23 chore(git): regenerate the mutation census after the pin flush change
