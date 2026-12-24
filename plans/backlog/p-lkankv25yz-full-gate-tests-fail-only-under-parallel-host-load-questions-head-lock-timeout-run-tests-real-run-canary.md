---
id: p-lkankv25yz
title: Full-gate tests fail only under parallel host load (questions_head lock timeout, run-tests real-run, canary)
status: proposed
priority: P2
area: event-store
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-03
createdBy: supervisor:fgos-kgyk@fg-server2
---

# Why

The tier-2 plan's release check went red 4 times on tests outside its footprint that pass alone: apps/fgos/tests/questions_head.rs:983 EventStoreLockTimeout (runs 3 and 4), test/scripts/run-test-canary.test.mjs:363 and run-tests.test.mjs real-run cases, a driver-loop scout test, fgctl git_wal_activation_gate.rs:349. Host load average was about 34 while other leads landed. A flaky full gate parks every plan's closing phase and blocks releases.

# Done when

Each named test either passes 10 consecutive full-gate runs at host load comparable to concurrent lands, or has a named cause and a fix (timeouts scaled to load or the shared resource isolated); evidence linked in this row.

# Notes

Evidence table: plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md (tickets c-3125902-1796286985696, c-3136100-1796289196459). Related: p-pn4q63tcf5 (event-store sweep NotFound in the same questions_head test).

2026-12-24: another intermittent case, reported by the lead of plan 261224-0717: `real_stream::the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer` in apps/fgos/tests/questions_hook.rs. It failed in gate c-13029-1798080552394 while two other release checks ran, and once on 2026-12-23 in a gate of plan 261223-0703 (plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/lead-261223-1452-phase-7-last-run-dispositions.md), whose files do not touch it; it passed at the branch point. Likely cause, not proven: the 2 s `STREAM_DEADLINE` in apps/fgos/src/wiring/questions_hook.rs passes under load and the hook falls back to the stale view.
