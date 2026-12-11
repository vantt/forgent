# Record of branch `archive/git-recover-worktree-create-dirty`

Verdict: ARCHIVED (snapshot of unrelated work in progress; code stays reachable through a tag)

- Tip: `958a48fbd4706041e33e87873e424c22ffe6203f`
- Dates: 2026-11-28 to 2026-12-08
- Commits not on main: 6 (8 counting merge commits)

A stash-style snapshot (index and working-tree commits) taken over `git-recover-worktree-create` before a worktree cleanup. Beyond the recover change, which is ported (see `../git-recover-worktree-create/README.md`), it holds unfinished typed-wake work (`packages/session-host/rust/src/pane_io.rs`, `tests/typed_wake.rs`, supervision wiring, command manifest edits) for the plan `plans/261128-0942-session-type-submits-enter`, whose impact report already exists on main. That plan landed its own version, and the snapshot is about 550 lines of conflicting dirty state, so it is not carried; the tag keeps it reachable.
The tip stays reachable through the annotated tag `archive/git-recover-worktree-create-dirty`.


## Commit subjects (oldest first)

- `aa7a15b17d` 2026-11-28 fix(git): recover settles a worktree operation whose writer is dead
- `d7b35c9d6e` 2026-11-28 chore(git): regenerate mutation census
- `374f2a9710` 2026-11-28 docs(git): report on dead-writer worktree recovery
- `55a1e1f8a1` 2026-11-28 style(git): format the dead-writer worktree recovery test
- `9eb0125596` 2026-11-28 fix(git): recover settles a dead writer's registered create whose checkout was used
- `497f57ae96` 2026-12-08 index on git-recover-worktree-create: 9eb0125596 fix(git): recover settles a dead writer's registered create whose checkout was used
