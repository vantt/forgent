---
id: p-rvfkpwjvud
title: Writing seats of different worktrees share one cargo build directory, so a seat compiles against another checkout's stale crates and reports false errors
status: wontfix
statusC: dropped
area: agent-confinement
workType: task
mergedInto: p-7eksvudkbk
created: 2026-12-23
createdBy: supervisor:fgos-apei@fg-server2
---

# Why

Every writing seat builds in the one `.fgos/runtime/seat/cargo-target` (docs/platform/agent-confinement/spec.md, resource `seat-cargo-target`). On 2026-12-23 the merge run of plan 261223-0703 (unit-run-1798019371634-59acfe09) spent its second and last writing round on a compile error saying `PackManifest::read_leaves` was missing. The method exists on that branch and not on main, and the producer reports that bumping file times with no content change cleared the error. The round changed no source file and took from 17:07 to 17:29.

# Done when

A seat never reuses crate builds of a checkout whose sources differ from its own; an owning test, or a measured run with two worktrees that differ in one crate, shows it.

# Notes

The cause (cargo judges freshness by file time, and the builds of another checkout look fresh) is the producer's inference; it was not reproduced separately. Same symptom as p-pxkuwxapom, which was fixed for land candidates only by giving each its own build directory, and p-q3vwjxfg6o for the release check. A directory per seat costs disk and cold builds, so weigh it against clearing the fingerprints of changed crates.
