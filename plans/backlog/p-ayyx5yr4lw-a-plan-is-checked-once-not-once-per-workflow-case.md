---
id: p-ayyx5yr4lw
title: A plan is checked once, not once per workflow case
status: proposed
area: workflow
workType: task
created: 2026-12-26
createdBy: agent:claude-5ifu@fg-server2
---

# Why

Every workflow case of a plan ran the plan check again, a median of about 86 s per case, so a multi-phase plan checked the same plan many times.

# Done when

Later cases of an unchanged plan take over the passed plan check; a new check is asked only when the plan content changes or main changes a file the plan names.

# Notes

Owner asked for it on 2026-12-26. Delivered by plan 261226-1853-plan-check-once.
