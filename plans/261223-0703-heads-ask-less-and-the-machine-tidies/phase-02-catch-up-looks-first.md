# Phase 2: The keeper's catch-up takes no slot when nothing is new

Capability: code:implement

## Inputs

- `plan.md`: criterion 3.
- `packages/land/rust/src/land.rs`: `catch_up`, `sync_held`, `fetch_and_fast_forward`.
- `packages/git/rust/src/remote.rs`: `inspect_remote`, the existing read of origin's refs.
- `packages/land/rust/tests/land.rs`: the `catch_up_*` tests.

## Steps

1. Leave `catch_up` as it is. A head's `session write` and `fgos land --catch-up` rely on its wait behind a land in flight
   (`supervision_verbs.rs`, `a_land_catch_up_beside_a_paths_land_in_flight_...`, and the `lock-busy` ticket retry).
2. Add `catch_up_if_behind` beside it, for the keeper only. First resolve the target with `checked_out_target`, so
   `land-target-not-checked-out` is still refused. Then read origin's tip of the branch with `inspect_remote`, and return at
   once when it equals both the local branch and the tracking ref `refs/remotes/<remote>/<branch>`. All three must match:
   other doors read the trunk from the tracking ref, so a stale one still needs the fetch.
3. When origin cannot be read, return that refusal and take no slot: a land must not wait behind a dead network. In every
   other case call `catch_up`. It may push land-door commits that main still holds unpushed, as every door that catches up
   does today; it refuses any other local commit `land-target-ahead`.
4. Tests: with the merge slot held by another process, it succeeds when nothing is new, is refused busy with a new commit on
   origin or an unreadable origin (by its own code), and is refused `land-target-not-checked-out` when main is on another branch; with only the tracking ref stale it
   takes the slot and refreshes the ref.
5. Say it in the land spec where catch-up is described.

`inspect_remote` runs with no lock lent (the tests in `refs_remote.rs` call it so). Do not add a second
reader of origin and do not change the Git door, which another running plan owns.

## Verify

`cargo test -p fgos-land` passes, then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
