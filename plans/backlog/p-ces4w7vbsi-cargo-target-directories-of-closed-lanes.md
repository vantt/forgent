---
id: p-ces4w7vbsi
title: "Cargo target directories of closed lanes outside any worktree have no reaping verb (packaging-distribution, priority medium; source: owner via Miu, 2026-11-20, root disk full)"
status: done
priority: P2
area: packaging-distribution
created: 2026-11-20
---

# Why

`/home/vantt/projects/forgent-worktrees` holds six `*-target` directories of closed lanes (about 20G) and the shared `devhost-target` (39G). They are not worktrees, so `fgos worktree remove` does not see them, and deleting them is left to hand-rolled commands, which the repo rules forbid.

# Done when

One verb lists the cargo target directories this project created, names the lane or worktree each belongs to and whether a process uses it, and removes those of closed lanes with `cargo clean --target-dir`; the shared dev host target is trimmed only when no build runs; an owning test covers a closed-lane target removed and a target in use refused.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 14, landed at cb09b81e75 (2026-12-04). `fgos worktree targets [--reap] [--json]` lists the project's cargo target directories with the lane each belongs to (`kind` land or lane), whether that lane is open and whether a process holds it; `--reap` removes the closed lanes' unused ones through `cargo clean --target-dir` and never the shared land target (kept as `land-target`) or a target a build holds (`in-use`). The listing logic is `fgos-distribution targets.rs` (`list`, `reap`, `in_use_by_process`), the wiring is `worktree::run_targets`, and a failed worktree listing refuses `worktree-listing-empty` rather than judging every lane closed. Proofs `packages/distribution/rust/tests/targets.rs` (`reap_removes_a_closed_lane_target_refuses_one_in_use_and_keeps_the_land_target`, `the_land_target_is_kept_even_when_no_build_runs`, `a_failed_clean_is_reported_not_swallowed`) plus the landing report `plans/261204-0915-tier-9-surface/reports/lead-261204-1533-phase-14-targets.md`.
