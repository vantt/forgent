---
id: p-pklgqkqglz
title: The supervisor moot-question drain cancels an owner question that asks to accept a done close
status: done
statusC: done
priority: P2
area: supervision
parent: p-u6geosaqa2
created: 2026-12-09
createdBy: supervisor:fgos-7clj@fg-server2
---

# Why

fgos-supervisor step 2 cancels every open question whose plan is done. A question that asks the owner to accept a close with a core criterion unmet (q-xi7sw4babg, plan 261208-1033) is only meaningful after the plan is done, so the drain would silently decide the deviation for the owner.

# Done when

The drain leaves open a question that asks the owner to accept a done close (or one raised after the plan went done), and a test or the skill text names that case.

# Notes

Seen at supervisor wake 2026-12-09 11:33. The question was left open by hand.
