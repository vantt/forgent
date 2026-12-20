---
id: p-kvujumakn7
title: "macOS: process-containment tree_ends is flaky and the macOS leg still leaves out eleven crates"
status: done
statusC: done
priority: P2
area: process
workType: task
created: 2026-12-19
createdBy: agent:claude-54vz@fg-server2
---

# Why

Run 50523172093 cross-os (macos-latest) cargo test is red on fgos-process containment_conformance::macos_tree::tree_ends alone (escapee survives only on drivers that name that escape); it also failed on main run 50504853514 and passed on 50520458332 and 50514786296. Eleven crates stay out of the macOS leg (fgos, fgos-questions, fgos-work-state, fgos-checkout, fgos-mailbox, fgos-execution-engine, fgos-run-supervisor, fgos-distribution, fgos-observe, fgos-workflow, fgos-coding), and the fgos app crate has about 133 red tests on macOS (doctor workflow/identity/supervision).

# Done when

cross-os (macos-latest) of ci.yml is green: tree_ends is stable or its expectation is fixed, and each left-out crate runs there or is named with its cause

# Notes

Found closing plan 261219-0124-macos-holder-lock-driver; the Windows leg's own red (npm test lock-driver-unavailable) is rows p-255ethjzzt and p-uaodratg6d.
