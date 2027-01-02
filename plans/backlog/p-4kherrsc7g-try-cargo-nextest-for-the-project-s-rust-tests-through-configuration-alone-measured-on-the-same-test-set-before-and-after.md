---
id: p-4kherrsc7g
title: Try cargo-nextest for the project's Rust tests through configuration alone, measured on the same test set before and after
status: proposed
area: coding-pack
workType: task
source:
  - discussion:ds-manamp7ukt
created: 2026-12-29
createdBy: shaper:fgos-5esw@fg-server
---

# Why

cargo test runs test binaries one after another. On fg-server, 105 recorded cargo runs over 5 minutes since 2026-12-20 used 1.5 of 24 cores (p50). In the release log keeper-release-1798523913503 the 228 test binaries took 33 minutes one after another, the longest 143 s. nextest runs tests of several binaries at once. The code already accepts it (commit 1a1f98fdb0, verify.tests.rust.run, results junit, report) and .config/nextest.toml exists, but the project does not set the three keys. Proposed first in plans/reports/handoff-261228-1310-faster-pre-land-verify.md; no row carried it.

# Done when

The same Rust test set has run at least three times with cargo test and three times with nextest at a stated parallelism on the same machine; wall time, CPU time, peak memory and the failing tests of each are recorded, and the project's configuration sets nextest or the row says why not. No test is skipped or loosened to make it pass.

# Notes

Risks: tests that share state or carry fixed deadlines go red when run side by side (see p-nv73qllhlz), other agents share the machine, and nextest does not run doctests (the run keeps cargo test for those). Needs a session that may run tests and change the project configuration on the host. Source: discussion ds-manamp7ukt section 3 row 33. Related: p-ly3lpnt4xk, p-nv73qllhlz.
