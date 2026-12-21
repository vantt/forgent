---
id: p-3h3wwbka2r
title: The developer CARGO_TARGET_DIR (~/.cache/forgent-cargo-target) has no budget trim and grew to 143 GB, while the trim door covers only land, release, seat and head targets
status: proposed
priority: P2
area: packaging-distribution
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-bgl6@fg-server
---

# Why

On 2026-12-12 the root disk stood at 89 percent (50 GB free of 457 GB). The largest holder was ~/.cache/forgent-cargo-target at 143 GB (debug/deps 95 GB, debug/incremental 42 GB). It is the Cargo target named by CARGO_TARGET_DIR in ~/.zshenv, so every interactive session, agent session and worktree that runs cargo or npm test builds into it. Cargo never removes old hashed artifacts: deps held 10405 files, with up to 782 copies per crate (fgos_observe), and each fgos test binary is about 500 MB. 515 stale test executables (59 GB, keeping the newest per crate) and incremental sessions older than one day (35 GB) were removed by hand and the cache went from 143 GB to 55 GB with no build failure. The budget trim built for p-owuhoifa2p (trim_land_target in apps/fgos/src/wiring/worktree.rs, budgets cleanup.landTargetBudgetGb, releaseTargetBudgetGb, seatTargetBudgetGb, headTargetBudgetGb and the floor cleanup.diskFreeFloorGb) lists only the land, release-check, seat and per-head targets under the main checkout, so this target is never trimmed and nothing warns while it grows.

# Done when

The Cargo target that CARGO_TARGET_DIR names for this project (read from the environment of the trimming process, not hardcoded) is trimmed through the same targets door and the same budget plus free-disk-floor rule as the other kept targets, oldest outputs first and only while no process uses it; it has its own budget key in core/config-standard and core/config-schema; doctor carries at most one read-only pointer row when it is over budget; the owning test in packages/distribution/rust/tests/targets.rs covers it; a measured day of normal work keeps it under its budget, with sizes before and after in the closing report.

# Notes

Source: owner request 2026-12-12 after a disk cleanup session (from 50 GB free to 169 GB free). Other holders found the same day, already handled: .git/fgos/mutation-runs 13 GB (its creator scripts/test-select-mutate.mjs was retired in 77019c291b on 2026-12-10, so it no longer grows; removed by the owner), target/mutation-checkout in the main checkout 9 GB (stale since 2026-11-28, removed with cargo clean), 4 dead land candidates 9 GB (freed with fgos git recover and the owner's dead-writer confirmation). Related: p-owuhoifa2p (budget trim of land, release, seat and head targets, done), p-ces4w7vbsi (targets of closed lanes, done), p-np7smclwwk (unit worktrees share the land target, done). Open question for the planner: whether the right fix is to trim this target or to point CARGO_TARGET_DIR at one of the already trimmed targets.
