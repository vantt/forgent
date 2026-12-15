---
id: p-xhvdv3zrcj
title: "CI red once: the run-supervisor test a_deadline_stop_names_a_provider_stop_on_the_screen times out waiting for the pane input on Ubuntu"
status: wontfix
statusC: dropped
priority: P2
area: supervision
workType: task
mergedInto: p-quvc4z22xy
created: 2026-12-15
createdBy: supervisor:fgos-mzem@fg-server2
---

# Why

On 2026-12-15 the process-containment workflow failed on ubuntu-latest for main 2e882e7999 (GitHub run 49543390210): supervise_terminal_fake_herdr::a_deadline_stop_names_a_provider_stop_on_the_screen_and_keeps_the_timeout_outcome panicked with 'timed out waiting for 2 things typed at the pane' (tests/shared/mod.rs line 30); the other 161 tests of that binary passed. Ubuntu is the only blocking system of that workflow, and its previous run on main, cd7eda1666, was green. A test that fails on timing makes main look broken and hides a real failure.

# Done when

- The cause is named with evidence: a slow runner, a race in the test, or a real fault in the deadline stop.
- The test passes repeatedly under CPU load without asserting less about the deadline stop, or the production fault is fixed.

# Notes

Seen once; that it is a timing flake is inferred, not proven. Of the commits between the two runs only ad3e207391 touched packages/run-supervisor (head_request.rs, route.rs), not the terminal stop path. The macOS and Windows failures of the same run are separate: both systems failed in the previous run too and are non-blocking by owner decision of 2026-12-08 (p-5zpg2d67jq covers windows_job::spawn_plumbing).
