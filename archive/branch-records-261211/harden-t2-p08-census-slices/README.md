# Record of branch `harden/t2-p08-census-slices`

Verdict: ARCHIVED (code stays reachable through a tag)

- Tip: `984847d5c24718e3e3f12a5bfbbd7bb5210d8f9a`
- Dates: 2026-11-09 to 2026-11-09
- Commits not on main: 2 (2 counting merge commits)

A small refactor: accept only the custody resource for ScopedCommit and Sync chains, and drop the compact-receipt reader "for a ledger version no repository holds". Main still reads compacted receipts (`wal.rs`, `land.rs`, `publication.rs`, `remote.rs`, and the compacted-ledger tests in `packages/git/rust/tests/incidents.rs`), and the patch conflicts in `wal.rs` and `scoped_commit.rs`. Removing a reader is only safe once no journal holds that ledger version, which this record does not prove, so it is not ported blindly.

The change is about 420 lines with its tests, over the size kept inline, so it stays on the tag `archive/harden-t2-p08-census-slices`.

## Commit subjects (oldest first)

- `c30a16440f` 2026-11-09 refactor(git): drop the compact-receipt reader for a ledger version no repository holds
- `984847d5c2` 2026-11-09 refactor(git): accept only the custody resource for ScopedCommit and Sync chains
