---
id: p-r6qto2vs6w
title: The help of `fgos backlog add` still offers priority P1-P3, which the verb refuses as retired
status: proposed
area: work-item
workType: bug
created: 2026-12-29
createdBy: supervisor:fgos-gcy3@fg-server
---

# Why

The --input help says `priority is P1-P3`, but the door refuses P1, P2 and P3 with `priority-retired` since commit b1d8f8a5ea. An agent that follows the help is refused, and a refusal in a head raises a help event that wakes the supervisor for nothing. Seen three times: twice in friction class backlog-add-help-lists-retired-priority (2026-12-22, 2026-12-24) and on 2026-12-29 by head:shaper-ds-manamp7ukt (event b431bcbab2503866).

# Done when

The --input text of `fgos backlog add` no longer offers P1-P3 and states what the door accepts (no priority, or P0 from the secretary; the tier is a value fact). Both sources agree and the help of the activated release shows it.

# Notes

The text is in packages/work-item/contracts/backlog-door.v1.json (line 13) and packages/host-runtime/contracts/command-manifest.json (near line 3284). Both were read on main on 2026-12-29. Text only; the refusal itself is right.
