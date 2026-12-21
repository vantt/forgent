---
id: p-22ej6x7loc
title: The keeper raises needs-judgement needs-missing for every running plan whose remaining phases are all parked
status: done
statusC: done
priority: P2
area: supervision
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-08
createdBy: supervisor:fgos-zwci@fg-server2
---

# Why

packages/supervision/rust/src/sources.rs:51 drops the lead Need for an all-parked plan (comment: no lead is started for it), but keeper.rs:243 then classifies any record without a Need as needs-missing and raises needs-judgement. A parked plan is a known, recorded wait, not a defect, so each one lands on the supervisor queue as a false judgement and hides real unnamed-lead cases. Evidence: periodic review unit-run-1796738414333-6778fc65 (2026-12-08) counted it for 261204-1306, 261205-0611, 261205-2218, 261205-1653-*, 261205-1709.

# Done when

A running plan whose remaining phases are all parked produces no keeper decision (or a hold naming all-parked), never a needs-judgement raise; an unnamed running lead with an unparked phase still raises needs-missing. Both cases are proved in the keeper's own Rust tests.

# Notes

Found by the hourly independent review, which could not raise it itself (p-k264v7n6an). Related: p-6csvjy3oqv (parked plan shown as parked in supervisor plans).
