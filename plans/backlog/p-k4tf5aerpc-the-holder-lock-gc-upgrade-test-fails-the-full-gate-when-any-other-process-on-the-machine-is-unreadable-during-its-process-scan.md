---
id: p-k4tf5aerpc
title: The holder-lock gc upgrade test fails the full gate when any other process on the machine is unreadable during its process scan
status: proposed
priority: P2
area: holder-lock
created: 2026-12-03
createdBy: lead:fgos-4u7n@fg-server2
---

# Why

test/rust-host/fgctl-upgrade.test.mjs:716 'holder-lock gate: a git that leaves a background gc while it borrows a lock passes upgrade and repair...' failed in two release checks of plan 261204-0028 (c-70923-1796328452764 at upgrade, c-87378-1796332519525 at repair) with git-predecessor-writer-live: process scan incomplete: 1 unreadable process(es) could be fgOS: pid N argv unreadable (argv, cwd and user unreadable), and passed in a land --test run at 03:39 the same day. The gate refusing an incomplete scan is the intended fail-safe; the test asserts a pass while the machine runs other confined workers whose /proc entries the scan cannot read.

# Done when

The test proves its behaviour without depending on which unrelated processes run on the machine (its scan is scoped to the processes the test owns, or the fixture supplies the process table), and the full gate passes it while other plans' confined workers run.

# Notes

Release check logs: .fgos/runtime/head-tickets/lead-forgent-261204-0028-tier-5-0470f/c-70923-1796328452764.log and c-87378-1796332519525.log.
