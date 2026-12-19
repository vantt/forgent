---
id: p-jt5odgcguq
title: "Tag run and owner-question records with the plan, so time per plan can be read without extra metrics (observe, priority medium; source: owner 2026-12-10 after the first read of p-mqxnwwhnf4)"
status: done
statusC: done
priority: P2
area: observe
source:
  - plan:261218-1500-phase-time-from-work-item-phase-facts
created: 2026-12-10
createdBy: agent:claude-5cs6@fg-server
---

# Why

Where a plan's time goes cannot be read per plan today. Run records carry no ref:plan, so m2-worker-time, phase-time and m2-recheck-time hold rows for 3 of 137 plans (all November). All 395 fgos.question.asked records lack ref:plan; the plan appears only in the question's own ref line, so one fgos questions show call per question was needed to attribute 47.3 h of owner wait since 2026-12-07. Evidence: plans/reports/measure-261210-1114-where-plan-time-goes-p-mqxnwwhnf4.md.

# Done when

For the five most recent done plans, fgos metrics query --def domains/coding/observe/definitions returns, per plan, owner wait (m2-owner-wait), unit run time (m2-worker-time) and phase time (phase-time) with no per-question lookup, and the existing definitions need no new record kind. The ref comes from the writer that already emits each record, not from a later join.

# Notes

Narrows p-mqxnwwhnf4, which stays open: refused or waiting lands, waiting for a seat or account and waiting on the machine still have no record. Related: p-kmavlfevvu, p-dbh2oykqk5.
