---
id: p-7pgk2ppji2
title: The supervisor may close the workflow cases of a plan that is done, without asking the owner each time
status: proposed
area: session-host
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-whst@fg-server2
---

# Why

A lead has no grant to close its workflow case, and `fgos can-i workflow close` answers `ask` for the supervisor. So a finished plan leaves its cases open and the owner is asked again: q-674qaaoowj, q-h6x64d4k5n and q-q2u77u7leb. On 2026-12-23 plan 261223-0527-fast-p-vt3mvsap3e left another one, wf-run-1797978654959-775b48aa. The owner chose option A of q-q2u77u7leb in the supervisor's chat on 2026-12-23: the supervisor closes this kind itself from now on.

# Done when

The supervisor persona of packages/session-host/contracts/head-permissions.v1.json may run `workflow close` for a case whose plan is `done`. A case of a plan that is not `done`, or that names no plan, is still not closed without the owner. A test proves both. The fgos-supervisor skill names the step in its Done plans section.

# Notes

Scope the owner approved: closing cases of done plans only. Not approved: closing a case of a plan that is not done, `workflow prune`, or any other wider grant. Related false raises from leftover cases: p-vpaiwcp6fh.
