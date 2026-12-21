---
id: p-5lzbe67n7y
title: "Keeper mail refused sender-share-full: answered-question resumes are dropped"
status: proposed
priority: P2
area: supervision
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-qn6v@fg-server2
---

# Why

Twice on 2026-12-19 (17:14, 17:27) the keeper door exited 1 because its mail was refused with sender-share-full (per_sender=10), so the asker of an answered question or a unit result was never told. Each one became a needs-judgement event for the supervisor.

# Done when

The keeper either never exhausts its per-sender mailbox share or reports the refusal as a typed fact the supervisor acts on, and no keeper-failed sender-share-full event appears over one day of normal running.

# Notes

Evidence: supervision events feb32d6f99e3105c (keeper:q-i6giav55pq) and 4e4a7b2498dc347e (keeper:run_unit-run-1797700239450-d360cf7f/producer/1_01).
