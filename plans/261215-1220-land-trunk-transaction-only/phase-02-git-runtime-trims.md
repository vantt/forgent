# Phase 2 — Git and runtime trims

Wave 1. Depends on nothing. Owner: one implementer. Split out of phase 1 by the red-team review so the critical path
(phase 1) is only the land crate.

Rebased on harden-next-round (2026-12-15): harden touches none of this phase's code beyond mechanical neighbours
(`packages/git/rust/src/lib.rs` gains `delete_guard` and `operation_id`; the lock registry's `land-target` entry is
still at `:119`). Main's `17e4e8ad28` changed `packages/git/rust/src/land.rs` (ignored-file collision check), not the
gate-candidate family. Harden phase 5m (parked) edits the lock registry for the Work locks: different entries.

## Overview
Delete what only the land gates used, below the land crate: the git crate's gate-candidate family, the `land-target`
lock, and the gate pool's Cargo targets under the land target. The land Cargo target root itself stays: the release
check builds into it (`fgos_git::LAND_CARGO_TARGET`, `docs/platform/run-supervisor/spec.md:410`).

## Related Code Files (owned by this phase, exclusively)
- Modify: `packages/git/rust/src/land.rs`, `packages/git/rust/src/lib.rs`: delete `gate_candidate`, `GateCandidate`,
  `free_dead_gate_candidates` and what only they use. Keep `LandRequest.files`/`apply_files` and the WAL intent `files`
  (`packages/git/rust/src/wal.rs:725-791`, `deny_unknown_fields`): land passes `files` empty; removal is a follow-up after one release, so an
  intent journaled by the old release stays readable.
- Modify: `packages/git/rust/tests/land.rs` (retire `gate_candidate_needs_no_slot_and_leaves_no_chain`,
  `gate_candidate_refuses_an_undeclared_conflict`, `gate_candidate_with_untracked_gate_output_is_removed_on_drop`,
  `discarding_a_gate_candidate_never_acts_on_the_repository_the_environment_names`,
  `a_gate_candidate_whose_builder_died_is_freed_and_a_live_builders_is_not`,
  `a_dead_gate_candidate_whose_recorded_tip_is_not_a_tip_is_kept_and_git_never_sees_it` — behaviour removed)
- Modify: `packages/holder-lock/contracts/lock-registry.v1.json` (delete `land-target`, its rank note) and the holder-lock
  tests or generated code that pin the list
- Modify: `packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`: the land target
  keeps "never reap whole"; its `pool/<k>` children (written only by the gate pool) become reapable as leftovers
- Modify: `docs/platform/git/spec.md` (gate candidates removed; `LandRequest.files` always empty from land, kept for
  WAL compatibility; land door path `packages/land/rust`)

## Verify
```
cargo test -p fgos-git --test land
cargo test -p fgos-git
cargo test -p fgos-holder-lock
cargo test -p fgos-distribution --test targets
```
`apps/fgos/src/wiring/supervision.rs:2560` (harden end state) still calls `free_dead_gate_candidates`; phase 7 deletes that call. The
mutation census is regenerated in phase 8 (code positions move in phases 1 and 2).
