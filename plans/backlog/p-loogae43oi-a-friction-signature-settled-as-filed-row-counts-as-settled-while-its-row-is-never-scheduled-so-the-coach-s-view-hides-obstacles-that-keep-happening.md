---
id: p-loogae43oi
title: A friction signature settled as filed:<row> counts as settled while its row is never scheduled, so the coach's view hides obstacles that keep happening
status: proposed
area: supervision
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-nktg@fg-server2
---

# Why

The coach settles a friction signature as filed:<row> once a backlog row owns it. The unsettled count then reads zero even when the row stays proposed and new records keep arriving. Measured by the coach on 2026-12-26: p-tnzd2tweod (opened 2026-12-19) has 8 of 8 plan-check-question-state-null records after the row; p-ek72npfrkg (2026-12-21) has 11 of 20 land-conflict-aborted; p-3p4v2masrz (2026-12-22) has 2 of 5 ort-lib-path-unset; p-plowcjzpob (2026-12-22) has 3 more refusals.

# Done when

It is decided and written in the coach's curation rule whether filed:<row> counts as settled while the row has no plan. The coach's view shows, for each filed signature, the records that arrived after its row was opened, or the signature stays unsettled until the row has a plan.

# Notes

Source: plans/reports/report-261226-1221-coach-order-ready-unreadable-and-owner-signal-words.md and supervision event 388c0926af3588e5. The counts are the coach's and were not re-measured.
