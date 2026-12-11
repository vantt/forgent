# Record of branch `git-recover-worktree-create`

Verdict: PORTED onto main

- Tip: `9eb0125596b7074b89b3d5d213e2a28165ee3d93`
- Dates: 2026-11-28 to 2026-11-28
- Commits not on main: 5 (6 counting merge commits)

`fgos git recover` now settles an unfinished worktree create, move or remove whose writer is proven dead, and a registered create whose checkout was already used is recorded as not completed with every byte kept. Main had refactored `recover` onto one settle door, so the change was ported by hand (not cherry-picked) with its tests and a spec and changelog entry. The branch's report is kept here as `report.md`.

## Commit subjects (oldest first)

- `aa7a15b17d` 2026-11-28 fix(git): recover settles a worktree operation whose writer is dead
- `d7b35c9d6e` 2026-11-28 chore(git): regenerate mutation census
- `374f2a9710` 2026-11-28 docs(git): report on dead-writer worktree recovery
- `55a1e1f8a1` 2026-11-28 style(git): format the dead-writer worktree recovery test
- `9eb0125596` 2026-11-28 fix(git): recover settles a dead writer's registered create whose checkout was used
