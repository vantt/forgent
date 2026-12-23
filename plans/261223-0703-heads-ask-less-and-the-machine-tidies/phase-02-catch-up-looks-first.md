# Phase 2: Catch-up takes no slot when nothing is new

Parked: the run frame and the validateApprove grant need the owner's answer to q-xa6uyitb4b. Lifts: q-xa6uyitb4b.

Capability: code:implement

## Inputs

- `plan.md`: criterion 3.
- `packages/land/rust/src/land.rs`: `catch_up`, `sync_held`, `fetch_and_fast_forward`.
- `packages/git/rust/src/remote.rs`: `inspect_remote`, the existing read of origin's refs.
- `packages/land/rust/tests/land.rs`: the `catch_up_*` tests.

## Steps

1. In `catch_up`, before `with_target_slot`, read origin's tip of the branch with `inspect_remote`. Return at once when it
   equals both the local branch and the tracking ref `refs/remotes/<remote>/<branch>`. All three must match: other doors
   read the trunk from the tracking ref, so a stale one still needs the fetch.
2. In every other case, a failed read included, go on exactly as today, under the slot.
3. Tests: with the merge slot held by another process, a catch-up with nothing new succeeds; with a new commit on origin it
   is refused busy; with only the tracking ref stale it takes the slot and refreshes the ref.
4. Say it in the land spec where catch-up is described.

`inspect_remote` runs with no lock lent (`backlog_door.rs` and the tests in `refs_remote.rs` call it so). Do not add a second
reader of origin and do not change the Git door, which another running plan owns.

## Verify

`cargo test -p fgos-land` passes, then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
