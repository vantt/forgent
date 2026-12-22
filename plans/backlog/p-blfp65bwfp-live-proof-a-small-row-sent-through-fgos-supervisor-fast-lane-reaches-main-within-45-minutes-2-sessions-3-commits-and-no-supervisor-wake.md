---
id: p-blfp65bwfp
title: "Live proof: a small row sent through fgos supervisor fast-lane reaches main within 45 minutes, 2 sessions, 3 commits and no supervisor wake"
status: proposed
priority: P2
area: supervision
workType: task
discoveredFrom: p-yncm5wec4t
parent: p-4wrkklzve5
goal: p-zo3fzdvn5e
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-hxkd@fg-server2
---

# Why

Criterion 15 of plans/261213-0816-fast-lane-and-unblocking is live-proof and owned by the supervisor. First trial, p-35tyozig4z on 2026-12-15: verb commit 660b87777d at 19:07:33, land ddd197a2b4 at 19:14:46, so about 7 minutes. History has 4 commits for it (plan, worker, land, close) against a limit of 3. Supervisor wakes occurred in that window and were not attributed to the row.

# Done when

One real one-hunk row is measured from the verb call to its land against all four limits, with sessions and wakes attributed to that row, and the numbers are recorded here; a limit that is missed gets its own row.

# Notes

Owner: supervisor. Measure with git log and fgos metrics query --kind fgos.supervisor.wake.

## Measured 2026-12-22, release 8f76c99e47b6, row p-hajxjxbhzu

Time about 45 minutes (limit 45): at the limit. Sessions: 1 lead and about 5 out-of-process runs (limit 2): missed.
Commits on main: 5 (limit 3): 34965038de, b079e9a09e, 9a09a10d5f, 9d363a2e4f, 4b3dfac8d2: missed. Supervisor wake:
no raise ticket found, not confirmed. Owner answers: none. Details: plans/reports/fast-lane-261222-1724-redefinition-proposal.md.
