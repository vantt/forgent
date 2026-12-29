---
id: p-wkfhqrhxk5
title: "Live proof: Store events written on one linked machine are readable on the other within 5 s, p95 (Store plan criterion 8)"
status: todo
statusC: in-flight
area: store
workType: task
notBefore: 2026-12-30T06:30:00Z
waitingOn: owner:supervisor
created: 2026-12-28
createdBy: agent:claude-xcsv@fg-server2
---

# Why

Criterion 8 of plans/261226-1756-store-fast-front is a live proof the plan does not wait for. Early reading on fg-server2, 2026-12-28 14:52 UTC: linkDelay count 100, p95 2275 ms; the other machine was not read.

# Done when

`fgos events status --json`, read on each activated machine at least 24 hours after activation, shows linkDelay over at least 100 events with p95Ms of 5000 or less, and both readings are recorded in this row.

# Notes

Follow-up of plans/261226-1756-store-fast-front; see its reports/closing.md.

Reading on fg-server, 2026-12-29 06:31 UTC, `fgos events status --json`: linkDelay count 100, p50Ms 985, p95Ms 3888, within the bound; steadyLinkHours of the fg-server2 clone 28. The count is the reading window as the verb reports it. Still missing: the reading on fg-server2 at least 24 hours after its activation. The next supervisor wake on fg-server2 takes it and writes it here.

Reading on fg-server2, 2026-12-29 13:35 +0700 (release activated 01:26): linkDelay count 100, p50Ms 1249, p95Ms 2992. Reading on fg-server, about 2026-12-29 15:19 +0700, pasted by the owner: count 100, p50Ms 1001, p95Ms 3590. Both are within the bound. Report: plans/reports/live-proof-261229-1335-store-link-delay-fg-server2.md.
