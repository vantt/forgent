---
id: p-27ykglom4f
title: An owner answer given in a shaper's chat cannot be recorded, so the question stays open after the discussion is closed
status: wontfix
statusC: dropped
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-tziq@fg-server2
---

# Why

On 2026-12-24 two shapers (ds-pv2ofknpmi with q-o3d5b5cpng, ds-bdhpy2vkim with q-j7ocf5rwak) reported that the owner answered in their chat. fgos questions answer refuses an agent session (answer-not-owner), which is the intended boundary, so the question stays open or has to be cancelled and asked again, and the owner is asked for the same decision twice.

# Done when

When the owner answers a store question in a head's chat, the head has one documented path that ends with the question recorded or closed without the owner deciding twice, and an agent still cannot record an answer as the owner's.

# Notes

Seen by the supervisor on fg-server2 from two coordination-help events; the chat answers themselves are the shapers' reports. Related rule: the answer boundary of plan 261218-1049-questions-gate-answer-boundary.
