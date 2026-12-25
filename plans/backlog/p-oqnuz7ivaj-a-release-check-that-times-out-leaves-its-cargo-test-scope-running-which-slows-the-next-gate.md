---
id: p-oqnuz7ivaj
title: A release check that times out leaves its cargo test scope running, which slows the next gate
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-ui3p@fg-server
---

# Why

On 2026-12-22 the release check ticket c-134952-1797932389447 settled at 18:24 with the rust check timed out, but its systemd scope fgos-gate-c-134952-1797932389447-1.scope still ran cargo test and the fgos_git test binary at 18:27. The gate seat had already passed to the next plan, so two suites shared one disk and the seat limit of one did not hold.

# Done when

When a release check times out or is cancelled, every process of its gate scope has ended before the ticket settles and before the gate seat is freed, and a test proves it with a child that outlives the timeout.

# Notes

Evidence: cargo pid 3143131 and test pid 147287 were both in that scope after the ticket ended. The ticket note also says its check checkout was not removed; whether the live processes caused that was not established. The slow test itself is row p-wqhrcfrpbq.

`fgos coding verify` uses the same step runner, so a verify that times out can leave its tests running too; this row covers it (source: closing report of plan 261223-2330-lead-verify-ticket).
