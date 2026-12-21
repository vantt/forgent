---
id: p-n2dcrvllq7
title: A friction entry cannot name a discussion as its subject
status: proposed
priority: P3
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-73uh@fg-server2
---

# Why

A shaper's obstacles are about its discussion, but `fgos friction record --subject discussion:<id>` is refused friction-invalid-input (kinds: backlog, case, executor, phase, plan, run, session, work). Seen 2026-12-19 from head:shaper-ds-qwiw5qjsjf (supervision event 2dcb6ded832ff113); the shaper's friction was lost.

# Done when

`fgos friction record --subject discussion:<id>` is accepted and the entry is queryable by that subject, or the shaper skill names the subject kind a shaper must use instead.

# Notes

Same gap as done row p-7nqygnztum (plan subject), now for discussions.
