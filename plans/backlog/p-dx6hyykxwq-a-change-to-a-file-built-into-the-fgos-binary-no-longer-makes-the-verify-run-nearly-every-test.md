---
id: p-dx6hyykxwq
title: A change to a file built into the fgos binary no longer makes the verify run nearly every test
status: proposed
area: coding
workType: task
created: 2027-01-02
createdBy: secretary:fgos-an6v@fg-server2
---

# Why

Measured on fg-server2 on 2027-01-02: after faster-verify landed, 19 of 23 verify runs still selected all Rust tests, about 23 minutes at the median. The reason recorded most often is that a file embedded in the fgos binary changed (convention.rules.v1.json, command-manifest.json, catalog.rs, bundle.rs, ace.rs), so every test that starts fgos is selected. Plan 261229-2303 lists narrowing this as out of scope.

# Done when

On real verify runs, a change to one of those embedded files selects only the tests that depend on what changed, with a measured before and after; across 50 consecutive real runs the median is under 10 minutes and the 90th percentile under 15. A test that can be affected is never skipped.

# Notes

Related: p-ly3lpnt4xk, p-wml7z4k6zz, p-4kherrsc7g, p-bgpcg6i5b7; plan 261229-2303-faster-verify-by-better-test-selection. Evidence: plans/reports/assessment-270102-1542-bottleneck-priority-order.md section 1.1.
