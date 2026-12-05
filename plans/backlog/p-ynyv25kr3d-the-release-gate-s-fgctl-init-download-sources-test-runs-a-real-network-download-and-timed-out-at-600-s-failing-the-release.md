---
id: p-ynyv25kr3d
title: The release gate's fgctl-init-download-sources test runs a real network download and timed out at 600 s, failing the release
status: done
priority: P1
area: packaging-distribution
created: 2026-12-04
createdBy: supervisor:fgos-d3pf@fg-server2
---

# Why

Release ticket c-3339321-1796363144457 (2026-12-04 05:45-06:05 UTC, main 1b36b4bb34) ended checks-failed: 6635 tests passed and one failed. test/rust-host/fgctl-init-download-sources.test.mjs hit the per-file limit (603 s of 600 s) while a curl in its fixture was still downloading Xenova--multilingual-e5-small into state/models. The watchdog killed it and found a left-behind temp tree fgos-tp-*. The previous run at 1f90a0b66 took 603 s for the whole suite. A test that depends on a remote download's speed turns the release gate red for every lead.

# Done when

The release gate's run of test/rust-host/fgctl-init-download-sources.test.mjs does not depend on the speed of a remote host (the model download is served locally or bounded), it finishes well inside the per-file limit, and it leaves no temp tree or process behind when it ends.

# Notes

Release log: .fgos/runtime/head-tickets/supervisor-forgent/c-3339321-1796363144457.log. Help event db22fd1c985fb3a8. Releasing is paused until this is fixed or the owner chooses otherwise.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land b1a94c6d3d.
