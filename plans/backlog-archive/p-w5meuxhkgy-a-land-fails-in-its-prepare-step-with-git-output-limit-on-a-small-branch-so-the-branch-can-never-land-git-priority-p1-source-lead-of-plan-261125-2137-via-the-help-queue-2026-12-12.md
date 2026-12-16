---
id: p-w5meuxhkgy
title: "A land fails in its prepare step with git-output-limit on a small branch, so the branch can never land (git, priority P1; source: lead of plan 261125-2137 via the help queue, 2026-12-12)"
status: done
statusC: done
priority: P1
area: git
workType: task
created: 2026-12-12
createdBy: supervisor:fgos-jlts@fg-server2
---

# Why

Branch domain-agnostic-item-component/p12 (tip b019071e15, 5 files, +432 lines) failed `fgos land` twice with 'prepare: git-output-limit', the second time on rc.23 after 22 minutes (ticket c-1645-1797046051003). The branch is small, so the bound is hit by a git read in prepare that scales with something else (history, the trunk, or regenerated render files), not by the branch diff. The friction class git-output-limit has 18 records on 18 refs since 2026-12-11 (last 2026-12-15), plus 4 in land-prepare-git-output-limit; it also stopped phases 6 and 7 of plan 261213-0816-narrow-test-evidence on 2026-12-15. Duplicate row p-lanlilkssr (a 12-line Cargo.lock diff refused the same way) is merged into this one. A retry by another role hits the same bound, so phase 12 of plan 261125-2137 and through it phase 16 cannot land.

# Done when

The land prepare step either completes for a branch of this size or answers a named refusal that says which git read overflowed and what bounds it; a regression test reproduces the overflow on the prepare read that hit it and proves the fixed path.

# Notes

Raised in help event 05e6c725c6d79c30; recorded by the supervisor. Relevant code: packages/git/rust/src/driver.rs (output-limit capture; a group-read fallback exists near line 3170 but evidently not on the prepare path).

## Root cause (verified 2026-12-12 by a read-only unit run; measured by the supervisor)

The overflowing read is `GitDriver::ignored_checkout_collisions` (`packages/git/rust/src/refs.rs:573`), called from `land_gate` (`packages/git/rust/src/land.rs:532`) inside `prepare_land`. It runs `git ls-files --full-name --others --ignored --exclude-standard -z` with the bound `PATH_LIMIT` = 67,108,864 bytes (`packages/git/rust/src/driver.rs:13`). In the main checkout the listing measured 64,181,373 bytes (97.8% of the bound); the cargo output the land's own gates write under `.fgos/runtime/land` pushes it over. The branch size is not the cause (0 commits behind main, 5 files).

Largest contributors: `.fgos/runtime/seat` 16.3 MB (111k paths, a cargo target), `.fgos/runtime/release` 13.8 MB (91k paths, a cargo target), `target/debug/incremental` 6.7 MB. The group-read fallback of commit ba80b4dc7d covers grouped path reads only, not this whole-tree listing.

Direction for the fix: the collision check should not need the full ignored listing of ignored runtime trees (bound it per directory, prune `.fgos/runtime`, or answer a named refusal that says which read overflowed). Workaround until then: `cargo clean --target-dir` on the two runtime cargo targets, or retry under low load. Source: plans/reports/supervisor-261212-1537-wake-land-ignored-listing.md.

Open point for the fix: there may be more than one overflowing read. The 23 friction records (classes git-output-limit, land-prepare-git-output-limit, git-output-limit-on-large-land) share one refusal code but differ in time to failure (6.7 s to 22 min). Only the p09b case is proven to be the ignored-files listing. Check each group before closing: the fast failures (a `land --paths` refused after 6.7 s on 2026-12-15, contradicting the claim that `--paths` always lands), and the p14 land with 713 changed paths (676 renames), which may overflow a diff read instead.
