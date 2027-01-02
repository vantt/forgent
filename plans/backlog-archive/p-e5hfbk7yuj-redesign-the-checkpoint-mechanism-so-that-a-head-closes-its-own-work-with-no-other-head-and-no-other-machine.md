---
id: p-e5hfbk7yuj
title: Redesign the checkpoint mechanism so that a head closes its own work with no other head and no other machine
status: done
statusC: done
area: work-state
workType: task
source:
  - discussion:ds-qrbrstb7ej
ceiling: execute
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

Closing the books waits on a supervisor or secretary head, on the owner hand session, or on another machine; without the owner nothing moves. Observed 2026-12-28.

# Done when

Any head that changes a work item can bring the rendered files up to date itself, on any machine, in seconds, from inside its cage; one bad item never blocks the others; nothing in coordination waits on a rendered file.

# Notes

Owner direction 2026-12-28: process lives in prose and doctrine; the binary and harness give fast, stable tools and the right infrastructure, and must not encode process. Found: (1) a new row keeps its text only as a pending file on the machine that made it, so another machine cannot render it (p-bxrrowpwra was rebuilt by hand); (2) one global batch: one bad reference refused every head; (3) the merge slot of main is held while history is walked (p-tzxd6f6fde); (4) closing a row done reads plan files of the main checkout, so it waits for the render; (5) only supervisor and secretary may run it; every other head is asked, so it asks them; (6) a confined caller is cut at 60 s (p-b2gs5epuy2) and then mails the hand-opened owner session. Supervision already reads plan status from the record over the file, so the render can be a view that nothing waits on.
