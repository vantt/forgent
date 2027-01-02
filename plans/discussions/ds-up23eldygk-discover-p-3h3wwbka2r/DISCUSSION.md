---
id: ds-up23eldygk
title: "Discovery: The developer CARGO_TARGET_DIR (~/.cache/forgent-cargo-target) has no budget trim and grew to 143 GB, while the trim door covers only land, release, seat and head targets"
status: settled
source:
  - p-3h3wwbka2r
created: 2026-12-24
case: wf-run-1798110482922-b52340a5
planner: head:planner-ds-up23eldygk
host: fg-server2-jdp2bv
---

# Discovery: The developer CARGO_TARGET_DIR (~/.cache/forgent-cargo-target) has no budget trim and grew to 143 GB, while the trim door covers only land, release, seat and head targets

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Extend the one kept-target trim (trim_land_target and the targets door) to also cover the directory named by the trimming process's CARGO_TARGET_DIR, under its own cleanup budget key and the existing free-disk floor. Planning must handle five points. (1) The shared trim writes CACHEDIR.TAG into any real directory it is given, so an env-named directory must not be auto-marked: require the tag to exist already. (2) The variable may be unset, relative, or name a land, release, seat or head target that is already trimmed; skip or deduplicate those. (3) The watcher tick trims only below the disk floor and the other triggers are worktree remove and targets --reap, so planning must check which trimming processes have the variable and whether these triggers keep the target under budget. (4) A new budget joins the proportional fit of all budgets against the disk total. (5) The measured day of normal work can only be proved on the activated release.

## 4. Quyết định đã chốt

**D1**

> Trim the developer target rather than repoint CARGO_TARGET_DIR: the item's Done-when requires it, so the planner question in Notes is answered by the item itself.

**D2**

> Read the directory from the trimming process's environment, never a hardcoded path (item Done-when).

**D3**

> Reuse the existing targets door, oldest-first order, in-use check and free-disk floor; add one budget key and at most one read-only doctor pointer row.

## Hand-off

**Outcome (the item as written)**

> The developer CARGO_TARGET_DIR (~/.cache/forgent-cargo-target) has no budget trim and grew to 143 GB, while the trim door covers only land, release, seat and head targets
> 
> 
> # Why
> 
> On 2026-12-12 the root disk stood at 89 percent (50 GB free of 457 GB). The largest holder was ~/.cache/forgent-cargo-target at 143 GB (debug/deps 95 GB, debug/incremental 42 GB). It is the Cargo target named by CARGO_TARGET_DIR in ~/.zshenv, so every interactive session, agent session and worktree that runs cargo or npm test builds into it. Cargo never removes old hashed artifacts: deps held 10405 files, with up to 782 copies per crate (fgos_observe), and each fgos test binary is about 500 MB. 515 stale test executables (59 GB, keeping the newest per crate) and incremental sessions older than one day (35 GB) were removed by hand and the cache went from 143 GB to 55 GB with no build failure. The budget trim built for p-owuhoifa2p (trim_land_target in apps/fgos/src/wiring/worktree.rs, budgets cleanup.landTargetBudgetGb, releaseTargetBudgetGb, seatTargetBudgetGb, headTargetBudgetGb and the floor cleanup.diskFreeFloorGb) lists only the land, release-check, seat and per-head targets under the main checkout, so this target is never trimmed and nothing warns while it grows.
> 
> # Done when
> 
> The Cargo target that CARGO_TARGET_DIR names for this project (read from the environment of the trimming process, not hardcoded) is trimmed through the same targets door and the same budget plus free-disk-floor rule as the other kept targets, oldest outputs first and only while no process uses it; it has its own budget key in core/config-standard and core/config-schema; doctor carries at most one read-only pointer row when it is over budget; the owning test in packages/distribution/rust/tests/targets.rs covers it; a measured day of normal work keeps it under its budget, with sizes before and after in the closing report.
> 
> # Notes
> 
> Source: owner request 2026-12-12 after a disk cleanup session (from 50 GB free to 169 GB free). Other holders found the same day, already handled: .git/fgos/mutation-runs 13 GB (its creator scripts/test-select-mutate.mjs was retired in 77019c291b on 2026-12-10, so it no longer grows; removed by the owner), target/mutation-checkout in the main checkout 9 GB (stale since 2026-11-28, removed with cargo clean), 4 dead land candidates 9 GB (freed with fgos git recover and the owner's dead-writer confirmation). Related: p-owuhoifa2p (budget trim of land, release, seat and head targets, done), p-ces4w7vbsi (targets of closed lanes, done), p-np7smclwwk (unit worktrees share the land target, done). Open question for the planner: whether the right fix is to trim this target or to point CARGO_TARGET_DIR at one of the already trimmed targets.

**Verify command**

> cargo test -p fgos-distribution --test targets

**Evidence**

> apps/fgos/src/wiring/worktree.rs:383-461 - trim_land_target lists only the land, release, seat and head targets; CARGO_TARGET_DIR is not read
> apps/fgos/src/wiring/worktree.rs:638 - worktree targets --reap runs the trim
> apps/fgos/src/wiring/worktree.rs:697 - worktree remove runs the trim
> apps/fgos/src/wiring/supervision.rs:3102-3125 - the watcher sweep runs the same trim, and only below the disk floor
> apps/fgos/src/wiring/supervision.rs:3039-3076 - over-budget caches are named from a fixed land, release, seat and head list
> packages/distribution/rust/src/targets.rs:321-341 - trim_shared_to_budget_and_floor marks each real directory with CACHEDIR.TAG; callers must pass only fgOS's own caches
> packages/distribution/rust/src/targets.rs:367-478 - only deps, build, incremental and .fingerprint entries are removed, oldest first, from a tagged, idle, non-symlink directory
> packages/distribution/rust/src/targets.rs:480-566 - a directory counts as in use by build lock, a cargo naming it, or an executable running inside it
> core/config-standard/cleanup.yaml:9-18 - existing budget keys and floor; none covers a developer target
> docs/platform/packaging-distribution/spec.md:187 - the spec describes the kept caches and must gain this one
> packages/distribution/rust/tests/targets.rs:218-342 - existing owning proofs for target trimming

Source: p-3h3wwbka2r

discussion: settled
