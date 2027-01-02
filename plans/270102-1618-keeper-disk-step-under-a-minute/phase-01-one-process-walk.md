# Phase 1: One process walk for all build directories

Capability: `code:implement`

## Inputs

- `plan.md` of this directory: Cause 1, criteria 1 and 2.
- `packages/distribution/rust/src/targets.rs`: `list`, `kept_caches`, `reap`, `free_builds`, `in_use_by_process`,
  `process_uses`.
- `packages/process/rust/src/facts.rs`: `file_users`, `lock_holders_many`, `scan`; both platform files.
- `apps/fgos/src/wiring/worktree.rs`: `run_targets`, `free_role_builds`, `trim_land_target`.
- `docs/platform/packaging-distribution/spec.md`, "Closed-lane cargo targets": the definition of "in use".

## Files it may write

The phase's row in the phase table.

## Steps

1. Write the failing tests first (cases below).
2. In `fgos-process`, add the many-file form of `file_users`: one walk of the process list that answers for a set of
   `(dev, ino)`. Make `file_users` its one-file case. Cover Linux and macOS; elsewhere it answers unknown as today. When the process list itself cannot be
   read, it answers unknown on Linux too (today Linux reads that as no users). macOS keeps comparing the device as 32 bits.
3. In `targets.rs`, answer "in use" for a list of directories from one such walk and one `scan`. Keep every rule of
   `in_use_by_process`, including "unknown counts as in use" and the nearest `.cargo/config.toml` rule.
4. Let `list` and `kept_caches` take their answers from that one pass, shared by both in `run_targets`.
5. In `reap`, ask `in_use_by_process` again after the age walk (`recent`) and before the marker is written, for each
   directory about to be removed. Keep it as `in-use` when the answer changed. Whether a lane is open stays judged at the
   listing: a worktree made again under the same name in that moment loses build output at most, never source.
6. In `worktree.rs`, split `run_targets` so the keeper can reap without the trim. The verb `worktree targets --reap`
   keeps its answer, `landTarget` included. In the same way offer the delivered removal without its closing trim; the verb
   `worktree remove` keeps the trim. Phase 3 calls both.
7. In the trim, search the worktrees for idle builds only when `below_disk_floor(main)` says so, decided in
   `worktree.rs` (it also covers every linked worktree); leave `trim_by_filesystem` unchanged.

## Cases to prove

- Many directories: the counting probe is asked once for the listing.
- A process starts using a directory between the listing and the removal: kept.
- The process list is unreadable: every directory counts as in use.
- A lock file shared by no process, an executable run from inside, a `cargo` with a relative target directory: as today
  (existing assertions stay, calls are updated to the new signatures).
- Above the floor the trim never asks for the idle builds; below it the order of the trim is unchanged.

## Verify

`cargo test -p fgos-process --test all file_users`, `cargo test -p fgos-distribution --test all targets`, and
`fgos coding test run --base <branch point>`. Pass: all green, no existing assertion weakened.

Then repeat the comparison in the measurement report (0 and 300 extra idle processes, CPU time, two rounds). The worker
returns the numbers in its result; the lead writes them into `reports/`. Pass: 300 extra processes add under 0.5 CPU seconds to one listing.

## Rollback

Revert the phase's commits; no stored data changes.
