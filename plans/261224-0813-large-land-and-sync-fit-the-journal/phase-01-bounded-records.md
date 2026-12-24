# Phase 1: Bounded land and sync records

Run budget: the owner approved 8 dispatches, 3 of them writing (q-6qpw77ggxa). On 2026-12-24 a low-disk refusal used the
third writing run before any agent started, so the owner approved one more case of at most 4 dispatches, 2 of them writing
(q-eujwsh2ns7, option A). A fix of phase 2 counts against the same 2. Its brief is `slices-phase-01-fix.json`.

Capability: code:implement. Decisions: D1, D3, D4. Criteria: 1 to 5, and the Git half of 7.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `packages/git/rust/src/land.rs`: `publish_land_with_settle`, `CheckoutProof`, `fingerprints`, `land_checkout_proof`,
  and the proof comparison in `recover_land_within`.
- `packages/git/rust/src/sync.rs`: every use of `Phase::SyncState` (start, continue, retry, finish, abort).
- `packages/git/rust/src/scoped_commit.rs`: `preflight_commit`, `compact_checkout`, and the foreign-checkout close that
  also calls `release_pin`.
- `packages/git/rust/src/wal.rs`: `Phase`, the transition check, `check_record_bound`, `PathSet`.
- `packages/git/rust/src/publication.rs`: `object_write`. `packages/git/rust/src/refs.rs`: `install_pin`, `release_pin`.
- `docs/platform/git/spec.md`: sections 8, 9, 10 and 20.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Write the tests of criteria 1, 2 and 4 first. Run them on the old code and quote the failures (`record byte bound`,
   `land-fingerprint-bound`). Size them by changed files, never by the length of `--writes`.
2. Land: move the `git diff` that lists the changed paths into one function used by publish and recovery. Record the
   digest form from Design. Read a listed proof into the same form, so recovery has one comparison. Drop the 4,096 limit,
   and look changed paths up in a set, since the list is no longer short. Reaching the 64 MiB read limit records no
   digest for that side, and recovery refuses such a record as invalid.
3. Sync: put the lists in one struct with one validation, taken from today's transition check. When the `SyncState`
   record would pass the bound, write the struct as canonical JSON with a durable blob write (reuse `object_write`, or
   move its body where both can call it), pin it at `refs/fgos/git-operations/<id>/state/candidate`, then append
   `sync-state-stored`. Pin before append, so no record names an object that may vanish.
4. Give all readers one function that returns the lists from either step. A blob that is missing or fails validation is
   recovery required. Move every reader named in Inputs to it.
5. Pins: a retry under a new id chooses between listed and stored again, because a longer id can cross the bound, and
   pins the blob under its own id. Both places that release a sync's pin release this one first. An absent pin is fine.
   When a record names the blob, a pin at another object refuses. When no record names one (a crash between pin and
   append), delete the pin at the value just read.
6. Write the tests of criteria 3 and 5. For the old forms, append a listed land proof and a listed `SyncState` by hand.
   Include a non-default permission bit, a foreign staged path, `git gc --prune=now` between start and continue, and a
   stop between pin and append.
7. Add `sync-state-stored` to `wal-record.v1.schema.json`. Update the spec: the land proof in section 9, the sync state
   in section 8, the record bound in section 10, and one entry in section 20 with cause, decision and proof.

Write no plan id, phase number or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-git` passes.
- `grep -rn "SyncState" packages/git/rust/src` shows only the type, the transition check, the writer and the one reader.
- `fgos coding test run --base <branch point>` shows no new red, compared by test name.

Two cargo builds that share a target directory cannot run side by side.

## Rollback

`git revert` of the phase commit, after `fgos git recover` has settled any open large land or sync.
