---
id: p-7l46do3egp
title: The keeper raises round-cap for a discovery whose last round is still finishing or has just landed its settled discussion
status: proposed
area: supervision
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-7sbj@fg-server
---

# Why

On 2026-12-25 on fg-server three needs-judgement round-cap events for coding/discover needed nothing, because each item's discussion landed as settled within a minute of the event. p-vj7naljiqw: event 00:21:07Z, discussion ds-jnj4vgo5um landed 00:21:09Z. p-3xlj2ihxxu: event 00:58:26Z, discussion ds-ucz6qbn3nv landed 00:59:13Z. p-2la4xozwby: discussion ds-dm5xddljfj landed 00:58:22Z, event 00:58:26Z. Each event makes a supervisor look up the row, the discussion and the case only to find that the work succeeded.

# Done when

The keeper raises round-cap for a discovery only when no live process on any machine still runs the item's case and the trunk it reads holds no discussion of that item; a test covers a last round still running and a discussion that landed just before the pass.

# Notes

Found by the supervisor in the wake of 2026-12-25 07:21. The cause was not traced; the times suggest the round count is judged before the last round's result is visible to the keeper. .fgos/runtime/keeper/runs.log on fg-server names none of the three items, so which machine ran them was not established. Related: p-cqzv55d2w6 (two machines discover one row; its p-kwhf2xc2mi case also raised a needless round-cap) and p-snxmbqhdd3 (rounds used up by refused starts).
