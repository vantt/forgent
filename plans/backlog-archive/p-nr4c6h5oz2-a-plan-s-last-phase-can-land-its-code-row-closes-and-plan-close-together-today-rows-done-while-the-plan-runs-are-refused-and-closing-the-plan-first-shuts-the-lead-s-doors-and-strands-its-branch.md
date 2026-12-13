---
id: p-nr4c6h5oz2
title: "A plan's last phase can land its code, row closes and plan close together: today rows done while the plan runs are refused, and closing the plan first shuts the lead's doors and strands its branch"
status: done
priority: P1
area: supervision
created: 2026-12-05
createdBy: supervisor:fgos-sq5u@fg-server2
---

# Why

On 2026-12-05 plan 261204-2320's lead could not land phase 11 (config fixture fix, changelog, row closes): the land door refused land-backlog-index-failed (drift-done-item-plan-running) because the rows were done while the plan was running. The lead landed the plan done first (893039cfd9); its request doors then answered plan-not-found, so branch stabilize-land-heads-units/p11 stayed unlanded and main's fgos-config authoring_equivalence test stayed red. The supervisor's attempt to set the plan back to running was refused by the same check. The same guard blocked plans 261127-1247 and 261201-1206 (see p-adv35azsca, p-tr2u3bdlce).

# Done when

A lead lands its final phase branch, the source row closes and the plan's done status in one land, or in an order the land door accepts, without an owner question or a hand land; a test proves the sequence.

# Notes

Owner question q-65dh26obul asks how to land the stranded branch this time. Event 8992d8bcd1dc9747. Code site: backlog index check in apps/fgos/src/wiring/portfolio.rs.

2026-12-12, plan 261207-1719-speed-stability-umbrella: d39a1319f5 (portfolio_check.rs, head-plan.test.mjs); this plan's own closing land (rows and plan done together) is the live proof; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
