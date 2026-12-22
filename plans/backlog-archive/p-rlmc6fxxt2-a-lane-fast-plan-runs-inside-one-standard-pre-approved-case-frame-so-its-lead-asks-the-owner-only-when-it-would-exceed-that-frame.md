---
id: p-rlmc6fxxt2
title: "A lane: fast plan runs inside one standard pre-approved case frame, so its lead asks the owner only when it would exceed that frame"
status: wontfix
statusC: dropped
area: workflow
workType: task
discoveredFrom: p-pabnpvvakr
created: 2026-12-22
createdBy: secretary:fgos-jsn2@fg-server2
---

# Why

The fast lane still stops twice for the owner on every plan before any code is written: the lead skill asks for approval of the case frame once per plan, and fgos gate check validateApprove answers ask while a lead holds neither gate ask nor gate grant. On 2026-12-22 plan 261222-1141-fast-p-pabnpvvakr (three files, cause known) parked on question q-ldsbvej2cn for both; plan 261220-1505-fast-p-e3tmgbbeuw parked earlier on validateApprove.

# Done when

The lead of a lane: fast plan whose writes stay inside the standard frame opens its case, reaches plan-validated and starts its writing run with no owner question and no hand-run grant. A plan past the frame, or one that touches a guarded path, is still refused or asked. Both behaviours have an owning test, and the fgos-lead skill text says the same.

# Notes

Direction agreed by the owner in the lead's session on 2026-12-22: pre-approve one standard frame for fast plans and count validateApprove as passed inside it. The figures put to the owner were an example, to be fixed in the plan: at most 12 dispatches, 3 of them writing, 6 files, no guarded path. This widens a standing grant, so the exact figures and the permission change are confirmed through the question store before the plan goes ready. Not verified: whether plan-validated really refuses without the validateApprove grant on a fast case; check that first. Separate cause of the same parks: p-huxlfxjbmv (workflow propose through the lead socket). Related: p-b2of3fofdk, p-3garyquwvj, p-blfp65bwfp.
