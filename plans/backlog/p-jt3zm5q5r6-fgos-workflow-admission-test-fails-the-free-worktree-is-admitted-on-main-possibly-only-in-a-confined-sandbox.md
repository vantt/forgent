---
id: p-jt3zm5q5r6
title: fgos-workflow admission test fails 'the free worktree is admitted' on main, possibly only in a confined sandbox
status: proposed
priority: P2
area: workflow
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-353f@fg-server2
---

# Why

On 2026-12-18 the lead of plan 261217-2009 ran packages/workflow tests/admission.rs by hand in its confined sandbox: a_writing_unit_is_admitted_once_binds_its_worktree_and_its_settle_releases_it panics 'the free worktree is admitted' (line 222) on main d01be050aa and on the plan tip alike. The release check never reached the test because its Rust step stopped earlier at the terminal-control red (p-4p463ojp5j, p-jiyel5iw52), so nobody knows whether trunk is red here or only the sandbox is.

# Done when

The test is run in a release gate seat on current main. Either it passes there and the sandbox-only cause is recorded, or it fails and the admission behaviour or the test is fixed so it passes in both places.

# Notes

Raised by help event 4ac177258c295dca (plan:261217-2009-macos-event-store-native-file-identity). Related trunk red: p-4p463ojp5j, p-jiyel5iw52.
