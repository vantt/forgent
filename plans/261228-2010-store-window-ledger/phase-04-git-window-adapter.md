# Phase 4: git adapter for window refs

## Context
The port of phase 2 on real git, reusing the event-ref machinery.
- `packages/store/rust/git/src/{lib.rs (FAMILIES, GitPlace::publish),chain.rs,commit.rs,walk.rs,record.rs,refs.rs}`.
- `packages/git/rust/src/remote.rs`: `list_remote_families`, `fetch_family`, `delete_claim_ref`, `Lease`;
  `families.rs`; `publication.rs` (admission for a Remote family).

## Files owned
`packages/store/rust/git/src/` (new `window.rs`, `lib.rs`, the files above), `git/tests/window.rs` (new);
`packages/git/rust/src/remote.rs` and `apps/fgos/src/wiring/origin_ref.rs` only for the rename below.

## Steps
1. One family row `refs/fgos/window/`: published, remote, local and remote delete, lock `event-seal`, no replace.
2. Commits are ordinary `seal` commits; the first of a ref carries the snapshot and has no parent. The walk accepts
   writers that start mid-numbering above the snapshot's `covers`; a ref without a readable snapshot is unusable and
   is never deleted.
3. Fetch with `fetch_family` (no fetch refspec, no config change) under the store's approved remote URL. Then delete
   mirrors whose ref the listing no longer holds. A ref that vanishes mid-fetch: list again.
4. Append: parent is the remote tip; a rejected push (two clones sharing a machine id) fetches and appends again,
   bounded like the event ref.
5. Delete: the existing leased delete. Rename `delete_claim_ref` to a name that says leased ref delete and move its
   caller; keep the recorded journal kind string unchanged.
6. Never push an old end day's unpushed local ref; remove it after its events are appended elsewhere.
7. Honour whatever phase 1 decided about journal records (compaction, drain).

## Tests (git/tests/window.rs, local bare origin)
Append, read back, first commit is an orphan with the snapshot; two deleters, one wins, the other finds it gone;
lease refused after the ref moved; stale mirror removed; unreadable or foreign ref named and left; killed push
recovered by the next pass; the shared event ref is untouched; SHA-256 repository. Run the port conformance function
if phase 3 is merged, else phase 8 runs it. `cargo test -p fgos-store-git -p fgos-git`.

## Risk
A large snapshot exceeds a walk or journal bound: report the bound and size, do not raise limits silently. Mirrors of
a remote the user also fetches with a wildcard refspec may keep objects alive: document.

## Rollback
No caller until phase 5. Revert.
