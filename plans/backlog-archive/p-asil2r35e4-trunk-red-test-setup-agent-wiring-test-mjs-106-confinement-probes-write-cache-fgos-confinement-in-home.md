---
id: p-asil2r35e4
title: "Trunk red: test/setup/agent-wiring.test.mjs:106 confinement probes write ~/.cache/fgos-confinement in HOME"
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-14
createdBy: secretary:fgos-qbbo@fg-server2
---

# Why

The closing gate of plan 261125-2137 phase 18 failed this Node check on a Rust-only change; it also fails at the branch point, so it is trunk red with no owner (supervisor event b4d623c25f3951e5).

# Done when

The test passes on main without writing outside its own temp directory, or its probe is moved to the test that owns confinement.

# Notes

Related trunk reds from the same event: convention-conformance.test.mjs (plans/backlog-archive STR* names, 121 post-cutoff violations) and mailbox_body.rs (event b28b7dfa72469b32); each needs its own owner row if none exists.
