# Phase 7: Dead land candidates are reclaimed or refused with the next verb; the land target has a size budget

Parked: writes packages/distribution/rust/tests/targets.rs inside plan 261204-1306 phase 3's footprint; that plan has not started and waits on 261204-1134 closing; lifts: plans/261204-1306-agent-shell-pinned-bash

Capability: `code:implement`. Row: `p-owuhoifa2p`. Depends on phase 1 (both write `packages/supervision/rust/src/land.rs`).

**Hold:** writes `packages/distribution/rust/tests/targets.rs`, inside plan `261204-1306` phase 3's footprint
(`packages/distribution/rust/tests/**`). Lift once that phase has landed.

## Facts

- Candidates live under `.fgos/runtime/git-candidates` (`prepare_land`, `packages/git/rust/src/land.rs:577-589`). After
  each land `free_retained_candidates` (`packages/supervision/rust/src/land.rs:506`) calls `free_retained_land_chains`
  (`packages/git/rust/src/incidents.rs:918`), which frees only finished chains of this land's writer or a writer proven
  dead, and returns the rest as notes. On 2026-12-04, 19 candidates of dead runs (about 17 GB) stayed: `fgos worktree
  remove` refused them `worktree-dirty-preserved` (`packages/git/rust/src/worktree.rs:529`),
  `worktree-delivery-unproven` (:1235, :478) and `resource-recovery-required` (`packages/git/rust/src/refs.rs:341`).
- The shared land target (`LAND_CARGO_TARGET`, land.rs:15) is "listed but never reaped"
  (`packages/distribution/rust/src/targets.rs:3`); it reached 70 GB. No budget or trim exists.

## Steps

1. For each of the three refusal states, decide from the candidate's real state: a candidate whose tip is on main (or
   whose dirt equals the landed tree) is freed by the same door; one holding work not on main is kept and the note names
   its path, its unmerged commits or dirty files, and the exact verb that recovers or removes it. Nothing is deleted
   that is not proven delivered (`fgos worktree remove --delivered-to` stays the only removal door).
2. A size budget for the land target: one new key in `core/config-standard/cleanup.yaml` and
   `core/config-schema/cleanup.schema.yaml` (not under `land`, a protected key); after each land, when the target is
   over budget and no process uses it (the targets door's existing `in_use` question), the targets door trims it (oldest
   build outputs first) until under budget. The default comes from today's measured size of one full build.
3. Tests: `packages/git/rust/tests/incidents.rs` (each refusal state: freed when delivered, kept and named when not);
   `packages/distribution/rust/tests/targets.rs` (over budget and idle is trimmed; in use is kept).
4. List the 19 candidates on this machine with the state each would get (report only; the supervisor runs the removal,
   host step 2).

## Verify

`cargo test -p fgos-git --test incidents`, `cargo test -p fgos-distribution --test targets` and `cargo test -p
fgos-supervision --test land` pass.
