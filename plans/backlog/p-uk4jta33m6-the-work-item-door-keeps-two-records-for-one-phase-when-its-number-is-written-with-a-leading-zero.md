---
id: p-uk4jta33m6
title: The work-item door keeps two records for one phase when its number is written with a leading zero
status: proposed
area: work-item
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-fafh@fg-server
---

# Why

`plan:<dir>#phase-3` and `plan:<dir>#phase-03` are accepted as two different items. A head that writes a status under the padded form changes a record that the plan table does not show, and a head that reads the padded form gets a stale or wrong status with no warning.

# Done when

Both spellings of a phase number address the same record, or the door refuses the spelling that is not in the plan's phase table and names the right one; existing twin records are reconciled; one owning test covers it.

# Notes

Seen 2026-12-24 21:34 (+07) with `fgos backlog show`: 261224-0813-large-land-and-sync-fit-the-journal has phase-3 `parked` (lifts q-dityrhbwwd) and phase-03 `running`; 261224-0529-one-unreadable-cwd-warning-per-run has phase-1 `parked` (lifts q-g5jmhnuico) and phase-01 `ready`. How the padded records were created was not established.
Seen again 2026-12-25 on fg-server: plan 261224-0737 held `#phase-1` running and `#phase-01` parked, and each checkpoint skipped its plan.md with land-reverse-load-refused (phase:1, reason-required, running to parked). The link between the two is inferred, not read in code. Duplicate row p-pea3eglq2r was closed into this one.
