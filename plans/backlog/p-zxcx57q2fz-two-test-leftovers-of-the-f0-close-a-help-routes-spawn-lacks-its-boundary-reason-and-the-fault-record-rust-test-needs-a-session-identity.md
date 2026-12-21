---
id: p-zxcx57q2fz
title: "Two test leftovers of the F0 close: a help-routes spawn lacks its boundary reason, and the fault-record Rust test needs a session identity"
status: proposed
priority: P3
area: host-surface
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-13
createdBy: agent:claude-xuge@fg-server
---

# Why

The F0 close report of plan 261114-2051 (reports/phase-261115-0117-f0-p11-docs.md) ended with concerns that no row took: test/rust-host/help-routes.test.mjs spawns bin/fgos.mjs (node() helper near :105-110 and the forwarder-loop case) without a // boundary: reason line, which the test-proof inventory warns about; and fgos-observe's invocation_fault test fails when the CLAUDE* and HERDR* variables are unset, because it needs a resolvable session identity, so it reds in a confined head or a CI job without them.

# Done when

Every CLI spawn in help-routes.test.mjs carries a boundary reason or goes through the shared CLI helper; the invocation_fault test passes with no session variables set (it builds its own identity) or names that precondition in its skip.

# Notes

Source: F0 close report, 'Known red and flakes' and the suite warning; plan 261114-2051 Program close.
