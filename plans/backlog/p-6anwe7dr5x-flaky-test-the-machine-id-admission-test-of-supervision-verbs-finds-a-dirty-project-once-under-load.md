---
id: p-6anwe7dr5x
title: "Flaky test: the machine-id admission test of supervision_verbs finds a dirty project once under load"
status: proposed
area: supervision
workType: bug
discoveredFrom: p-jratddrj7p
created: 2026-12-24
createdBy: lead:fgos-we2j@fg-server
---

# Why

apps/fgos/tests/supervision_verbs.rs, test a_missing_or_invalid_machine_id_refuses_admission_without_a_lead_or_a_commit, failed at line 1363: git status --porcelain of the scene project was not empty after a supervisor wake. Seen once, in closing gate c-8519-1798129089658 (2026-12-24, plan 261224-0813, tip 3f6b7f77db); it passed in the second pass of the same gate, so the gate lists it as introduced and can stop any plan. The assertion prints no path, so the gate log does not say what was dirty.

# Done when

The path that was dirty and its writer are named, the cause is fixed in production code or in the fixture, the assertion that a refused admission leaves the project clean is kept, and the test passes 20 runs in a row under load.

# Notes

Cause not investigated; a link to the Git changes of plan 261224-0813 is not excluded by a run on that branch alone. No other gate log on fg-server shows this failure (searched 2026-12-25). Same kind of gate red as p-ln6kvsltgm and p-34cny24m3f.
