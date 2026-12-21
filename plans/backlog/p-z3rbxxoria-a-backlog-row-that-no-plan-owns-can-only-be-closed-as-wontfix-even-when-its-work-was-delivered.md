---
id: p-z3rbxxoria
title: A backlog row that no plan owns can only be closed as wontfix, even when its work was delivered
status: proposed
priority: P2
area: supervision
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-x2in@fg-server2
---

# Why

The plan-close fix lets a source row of a closed plan go straight to done, but a row with no plan (delivered by a direct land) has no backlog-to-done transition. Two rows closed that way on 2026-12-16 (p-wrpeybqr2e, p-drdv6kh4m4) and seven more from an earlier session: each was recorded as wontfix with the delivery evidence in its reason, so the done count understates delivered work and the status says the opposite of what happened.

# Done when

A row with no plan can be set to done through the work-item door when the closing call names delivery evidence (a commit on main or a ticket), and a row whose work is not delivered still cannot; the nine rows closed as wontfix for delivered work are re-recorded as done.

# Notes

Found by the supervisor on 2026-12-16 while checking the closed rows. Related to the plan-close fix in plan 261215-2006-plan-close-brings-source-rows-to-done.
