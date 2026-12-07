# Phase 10: Finished transfer chains leave the git journal

Row: p-52fegurlvx. Discussion §3 row 24. Capability: `code:implement`.

## Inputs
- `packages/git/rust/src/wal.rs` :3326-3378 (transfer chains excluded from compaction).
- `packages/git/rust/src/incidents.rs` :664 (`compact_git_journal`, drains Worktree and Refs chains).
- `packages/git/rust/tests/incidents.rs`, `docs/platform/git/spec.md`, done rows p-djrgdijd2c, p-yx3a7mmhz6.

## Footprint
`packages/git/rust/src/wal.rs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`,
`docs/platform/git/spec.md`, `changelog.d/261207-1719-umbrella-git-journal.md`.

## Steps
1. Spec first: write the rule (a finished RemoteFetch or RemotePush chain whose pin is released or whose transfer
   settled is compactable; an unfinished one is kept for recovery) in the git spec.
2. Extend `compact_git_journal` (or the transfer's own settle) to drain those chains. No new verb.
3. Owning proof in `tests/incidents.rs`: a backlog of finished transfer chains drains; an interrupted transfer stays
   recoverable.
4. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-git --test incidents` green. The live `fgos git status` timing is taken in phase 11 on the
released build.

## Rollback
`git revert` the phase commit; compaction removes only finished chains, so nothing to restore.
