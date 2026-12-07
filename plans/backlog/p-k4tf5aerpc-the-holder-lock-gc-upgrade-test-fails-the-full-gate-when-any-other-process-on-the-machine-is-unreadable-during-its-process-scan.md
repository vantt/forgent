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

Owner answer q-hpop5mji6y (option A, 2026-12-04): close plan 261204-0915-tier-9-surface phase 3 without the gc-test clause, record it as named debt, and keep this row open. The gc clause needs a fixture or a scope option for the git gate's process scan (`fgos internal quiesce-scan --workspace-only` walks the real `/proc`; there is no process-table port), which is a new mechanism RUL104 (better, not bigger) makes the owner pick, and a first attempt that loosened `route.rs` was reverted in review because it weakened the fail-closed path without touching the gate.

What landed instead, at b1f2a1e4ee (2026-12-04), narrows how often the failure hits: an unreadable process only blocks when it could be fgOS — one whose argv was read and runs nothing of fgOS (a shell, an editor, another tool's worker) cannot be a predecessor writer, however much else of it is hidden — while a hidden argv or an argv running fgOS still refuses by pid (`could_hold` in `git_gate.rs`). The scan list is also held to its own count: a scan with no `unreadableProcesses` array, a non-array list, or a list whose length differs from `unreadable` is malformed and never passes (`unreadable_list_matches_count`). So the row's own symptom — a scan that could not read some unrelated process — no longer fails the gate where that process's argv was readable; a process hidden down to its argv still does, and the test that must prove the gate passes beside such a process is still missing.
