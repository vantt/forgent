---
id: p-ldgg5up76w
title: Streamed thinking deltas from a reasoning executor fill a unit's maxOutputBytes and close it with no edits
status: done
priority: P2
area: runner
created: 2026-12-02
createdBy: supervisor:fgos-5yvl@fg-server2
---

# Why

Unit unit-run-1796245732838-cfe6b1f6 (plan 261202-1059 phase 5) failed over to deepseek (thehive) because gemini/tetnu and gemini-lite/mucdong are quarantined; deepseek's streamed reasoning deltas filled the 10 MiB maxOutputBytes cap in about 12 minutes and the unit closed with outcome output-limit and no edits. Any code:implement failover onto a reasoning executor burns a unit this way.

# Done when

A code:implement unit bound to a reasoning executor that streams thinking deltas does not close on output-limit for thinking bytes alone: either thinking deltas are not counted against or not written to the captured output, or the executor is excluded from the pool for that reason, and a test owns that behaviour.

# Notes

Reported by the 261202-1059 lead in supervisor help event 77b64b47f503fb8f (2026-12-03). Lead worked around it with a soft --provider claude preference. Also check why both gemini executors are quarantined at once.

Full release gate green at a85112d263 (release check c-93082-1796319197385). Landed in 789da31df9 with p-3jtwwzchjl (same cause); proof `streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does`.
