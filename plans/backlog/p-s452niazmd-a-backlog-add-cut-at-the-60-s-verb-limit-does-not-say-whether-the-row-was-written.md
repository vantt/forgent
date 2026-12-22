---
id: p-s452niazmd
title: A backlog add cut at the 60 s verb limit does not say whether the row was written
status: proposed
area: run-supervisor
workType: task
created: 2026-12-22
createdBy: planner:fgos-mj7d@fg-server
---

# Why

A head's backlog add goes through the head request socket, which kills the verb at its time limit and answers only verb-timeout. The caller cannot tell whether the row was recorded: a retry may create a duplicate and stopping may lose the row. On 2026-12-22 a planner on fg-server2 got verb-timeout twice for one row, stopped retrying, and asked the secretary to open it (it became p-qs6jwxxcqi).

# Done when

After a backlog add is cut by the time limit, the caller learns from the answer, or from one repeat of the same call, whether the row exists and its id, and repeating the call never creates a second row; one test cuts an add at the limit and proves both.

# Notes

Owner agreed to open this row on 2026-12-22. Code: packages/run-supervisor/rust/src/head_request.rs answers verb-timeout after killing the process group. backlog add takes no --key, while set, link, import and claim do; a replay key on add is one possible way. Why the add took over 60 s was not measured. Related: p-b2gs5epuy2 (checkpoint cut at the same limit), p-nozjvg2be3 (workflow propose cut under load), p-rzlkzrxfc7 (a refused add leaves an accepted event).
