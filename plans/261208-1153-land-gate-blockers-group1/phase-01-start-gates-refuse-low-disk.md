# Phase 1: Land and release gate refuse below the disk floor

Capability: `code:implement`. Row: `p-inh62ci72t` (first half of its done-when). Acceptance criterion 1.

## Inputs

- `packages/process/rust/src/facts.rs`: `capacity_hold(path, memory_floor_mb, disk_floor_gb)` and `disk_space`; the one
  free-disk reading. Read only; do not add a second reader.
- `packages/run-supervisor/rust/src/controller/launch.rs:616-640`: `read_capacity_floors`, `worker_start_hold`, the
  worker seat's refusal `capacity-held`. Reuse both; the floor key is `supervisor.diskFreeFloorGb` (a start gate).
- `apps/fgos/src/wiring/supervision.rs`: `run_land` (line about 3702), where `fgos land` enters the land door.
- `packages/run-supervisor/rust/src/head_request.rs`: `release_check`, the release run entry and `take_gate`
  (about 2570); a gate refuses before it makes a checkout.
- `docs/platform/supervision/spec.md` and `docs/platform/run-supervisor/spec.md` for the refusal vocabulary.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`changelog.d/261208-1153-land-gate-blockers-start-gates.md`.

## Steps

1. Prior art: `git log -S'capacity_hold'` and `-S'worker_start_hold'`; say in the land message which door was reused.
2. In `run_land`, for a land that runs gates (a branch land and a `--paths` land; not `--catch-up`), call the same
   hold the worker start uses, with the project root, before any candidate is made. A hold refuses `capacity-held`
   with the text `capacity_hold` returns (measured GiB and floor) and the way out: "a watcher tick frees disk;
   `fgos git recover` frees candidates now".
3. In the release gate, call the same hold in `release_check` and the release run before `take_gate` waits or makes a
   checkout; the ticket settles `refused` with code `capacity-held` and the same text.
4. A floor of 0 or an unreadable filesystem never holds (the existing rule of `capacity_hold`); no new config key.
5. Changelog fragment: a land and a release gate refuse `capacity-held` below the floor.

## Verify

Owning proofs (one per door, the shared reading is already proven in `facts.rs`):
- `apps/fgos/tests/supervision_verbs.rs`: a land with `supervisor.diskFreeFloorGb` set above any real free space is
  refused `capacity-held` naming both numbers, and no candidate directory exists afterwards.
- `packages/run-supervisor/rust/tests/head_request.rs`: a release check under the same floor settles `capacity-held`
  and makes no checkout; with floor 0 it proceeds.

Run `cargo test -p fgos-run-supervisor --test head_request` and the one `supervision_verbs` test first, then
`cargo test -p fgos-process`.

## Rollback

Revert the commit; no state is written.
