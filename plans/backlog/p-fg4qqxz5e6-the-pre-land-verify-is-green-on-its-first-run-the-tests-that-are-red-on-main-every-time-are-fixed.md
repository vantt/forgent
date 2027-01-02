---
id: p-fg4qqxz5e6
title: "The pre-land verify is green on its first run: the tests that are red on main every time are fixed"
status: proposed
area: coding
workType: task
created: 2027-01-02
createdBy: secretary:fgos-an6v@fg-server2
---

# Why

Measured on fg-server2 on 2027-01-02 (.fgos/runtime/test-affected-runs.jsonl): 0 of the last 10 verify runs were green on the first run, so each one repeats work and compares with the branch point. Repeated reds: fgos-secrets::all, fgos-agent-context-engine::all, fgos-store-sqlite::eight_writers, test/setup/instruction-projections.test.mjs, test/setup/git-mutation-census.test.mjs, two authority_verb tests, two_clones_meet_through_window_refs, a_remote_start_creates_a_head. Causes are not yet read. Slowness is a main source of congestion and the owner asks for a strict bar on speed work.

# Done when

18 of 20 consecutive real verify runs report green: true on the first run, read from test-affected-runs.jsonl, and every red named above is fixed or has a named cause and owner. No test is weakened or skipped to get there.

# Notes

Gathers the reds; related rows: p-jjtybtdbvd (eight writers), p-uvb6zjvyaa (mutation census), p-cb3mo4m4k6 (instruction projections), p-ch3ylgdvwj (who owns trunk red), p-drgduss52o, p-kgrxu2dkd2. Evidence: plans/reports/assessment-270102-1542-bottleneck-priority-order.md section 1.2.
