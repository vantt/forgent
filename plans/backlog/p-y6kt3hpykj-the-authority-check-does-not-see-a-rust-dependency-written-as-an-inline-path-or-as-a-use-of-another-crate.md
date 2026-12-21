---
id: p-y6kt3hpykj
title: The authority check does not see a Rust dependency written as an inline path or as a use of another crate
status: proposed
priority: P3
area: component-authority
workType: task
discoveredFrom: p-qshb4uhujq
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-17
createdBy: planner:fgos-f3td@fg-server
---

# Why

The Rust reader (domains/coding/rust/src/authority/check/rust.rs) reads only `mod x;` and `use crate::...;`. A call written inline, such as `crate::pull_order::commitment_hold(...)` in packages/supervision/rust/src/portfolio.rs, makes no edge, and a `use fgos_git::...` is judged only as the Cargo edge between the two crate root files, never on the file that uses it. A text count on 2026-12-18 found about 1015 inline `crate::` path lines outside test code in 223 source files. So the answer of no violation covers less than it says, and a file can break a layering without the land check seeing it.

# Done when

The reader reports an edge for an inline crate path and for a use of a workspace crate, on the file that writes it, or the owner decides the reader stays as it is and docs/platform/component-authority/spec.md names the limit. The number of new violations is measured before the change starts to refuse lands.

# Notes

Found while planning p-qshb4uhujq. This widens what the check refuses, so the measure comes first and the owner decides. Different from p-prmd22ehtl, which is about contract consumption by exec, request, event or document.
