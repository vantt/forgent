---
id: p-vbl3zapcjv
title: Point stale test citations at golden_standard.rs once the config-reader Node tests are retired
status: proposed
priority: P3
area: packaging-distribution
workType: task
discoveredFrom: p-e3tmgbbeuw
created: 2026-12-20
createdBy: lead:fgos-2p5g@fg-server2
---

# Why

Branch fast-p-e3tmgbbeuw/p01 (commit 96a52aa155) deletes test/runner/herdr-claude-invocations.test.mjs, herdr-provider-invocations.test.mjs and execution/committed-config-login-stores.test.mjs; docs/platform/secrets/spec.md lines 66 and 269 cite herdr-claude-invocations.test.mjs as evidence, and test/suite-baseline.json still lists the three files (timing data only).

# Done when

After that branch lands, docs/platform/secrets/spec.md cites the owning Rust tests in packages/config/rust/tests/golden_standard.rs and no maintained doc cites a deleted test file.

# Notes

Found by the review of p-e3tmgbbeuw; the suite baseline refreshes on its own at the next timing capture.
