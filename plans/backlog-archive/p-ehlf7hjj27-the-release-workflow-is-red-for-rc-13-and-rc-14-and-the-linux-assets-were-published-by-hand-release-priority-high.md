---
id: p-ehlf7hjj27
title: The Release workflow is red for rc.13 and rc.14 and the Linux assets were published by hand (release, priority high)
status: done
statusC: done
priority: P1
area: unplaced
mergedInto: p-z5qjzipe52
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

v0.2.0-rc.14 Release run failed: cargo audit (serde_json advisories), windows msvc jobs, shell-lint, cargo workspace, cargo test herdr-dashboard; rc.13 also failed.

# Done when

The Release workflow is green for the Linux target, or the Windows jobs are decoupled from it.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
