---
id: p-xvqtjidt3w
title: "macOS CI leg: read the first main run of npm test and list each remaining failure with its owning row"
status: proposed
priority: P3
area: packaging-distribution
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-54vz@fg-server2
---

# Why

The macOS node-suite plan landed with its live-proof criterion open: only a CI run of main on macOS-latest shows whether the npm test step now runs to the end. The git WAL gap was lifted from the gap table at land, so the former git-wal tests now show their real macOS cause.

# Done when

On the first main CI run that carries the plan, cross-os (macos-latest) runs its npm test step to the end, and the step is green or each remaining failure is listed in plans/261217-2011-macos-node-suite-portable/reports/macos-leg-after.md with its cause and the backlog row that owns it.

# Notes

Source: plan 261217-2011-macos-node-suite-portable criterion 7 (live-proof, owner: the plan's lead). Gap table: test/helpers/macos-gaps.mjs; deleting a gap's line lifts its tests.
