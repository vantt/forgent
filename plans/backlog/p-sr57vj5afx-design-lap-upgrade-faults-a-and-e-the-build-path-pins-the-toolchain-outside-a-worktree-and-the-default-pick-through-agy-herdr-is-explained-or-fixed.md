---
id: p-sr57vj5afx
title: "design-lap upgrade faults (a) and (e): the build path pins the toolchain outside a worktree, and the default pick through agy-herdr is explained or fixed"
status: proposed
priority: P2
area: config
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-lti6@fg-server2
---

# Why

Upgrading design-lap to rc.10 surfaced five faults; (b), (c) and (d) were fixed or written down (d17ff9760d, c402f5043d). (a) the documented build path does not pin the Rust toolchain outside a worktree, and (e) the default executor pick through agy-herdr was not explained; both need a session on design-lap.

# Done when

(a) the documented build path pins the toolchain, or doctor names the missing pin; (e) the default pick through agy-herdr has a cause and a fix or a decision, checked on design-lap.

# Notes

Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-lndtbwbjjl that is still open.
