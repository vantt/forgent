---
id: p-yold5al67r
title: The same plan can run on two machines at once and produce two divergent implementations (supervision, priority high)
status: proposed
priority: P1
area: supervision
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

Plan 261205-1709 (host fg-server2) was also done on fg-server as stabilize-install/a3 and again as stabilize-install/w1; the two diverge, and w1 has config and git backups that a3 lacks.

# Done when

Starting a plan fails when its branch or lead already exists on another machine (origin), and the refusal names it.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
