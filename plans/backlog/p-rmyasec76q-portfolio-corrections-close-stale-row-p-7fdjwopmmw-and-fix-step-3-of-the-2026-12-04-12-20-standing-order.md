---
id: p-rmyasec76q
title: "Portfolio corrections: close stale row p-7fdjwopmmw and fix step 3 of the 2026-12-04 12:20 standing order"
status: proposed
priority: P2
area: supervision
workType: task
source:
  - discussion:ds-paus4buons
created: 2026-12-20
createdBy: shaper:fgos-iz57@fg-server
---

# Why

Discussion ds-h3mryszto4 §3 points 29-30 (2026-12-20). (1) p-7fdjwopmmw (P1) asks the gateway to drop goalTier, but apps/fgos-gateway/src has no goal-tier mapping since 0cc9002e66 (2026-12-16). (2) The owner said step 3 of that order (at most one lane works on fgOS itself) rests on a wrong premise: every lane in this repository is fgOS work, other projects run in their own folders on a compiled fgOS.

# Done when

p-7fdjwopmmw is closed by a plan or marked superseded with the commit that delivered it; step 3 of the 2026-12-04 12:20 order is corrected by the secretary in the owner's words.

# Notes

Secretary's files. Part of the goal chain, discussion ds-paus4buons.
