---
id: p-sqzkod5bdc
title: "A faulty commit wastes a whole finished run: 67 minutes of work are thrown away and redone"
status: wontfix
statusC: dropped
priority: P1
area: runner
workType: task
created: 2026-12-15
createdBy: agent:claude-v5dw@fg-server2
---

# Why

A run that had reached its result was lost because one bad commit invalidated it, and the work was redone from the start (67 minutes observed). Nothing salvages the good part of a run when a late step fails.

# Done when

A failure in the commit step after a run has reached its result keeps the run's output and retries only the commit step, proven by a test that fails the commit once and checks the run is not repeated.

# Notes

From the owner's open-items review 2026-12-15 (item 1b). No row or plan covered it.
