---
id: p-2rrz76g6lv
title: "One umbrella plan for speed, bottleneck removal and stability: every related backlog row, discussion and plan gathered, landing and release blockers first (supervision, P1; owner 2026-12-07)"
status: done
priority: P1
area: supervision
created: 2026-12-07
createdBy: secretary:fgos-sifj@fg-server2
---

# Why

Owner 2026-12-07: delivery feels slower and less stable with each earlier plan toward the same goal. Related work is spread over many rows, discussions and plans (land and release failures, merge-slot wait, disk and memory exhaustion, flaky tests, blocked lands, unit-run reliability), so nothing shows what matters most or what overlaps.

# Done when

One settled discussion and one ready plan list every related backlog row, discussion and plan with its disposition (in the plan, left to a running plan, or out of scope with a reason), ordered so the items that block landing and releasing come first; each item names the evidence that it helps.

# Notes

Running plans 261205-1653-stabilize-unit-runs-release-and-heads and 261205-1653-stabilize-speed-resources-and-flaky-tests keep running: the shaper references them and settles overlaps, it does not absorb or restart them. Candidates found by Miu 2026-12-07: p-nncz5kvdtl, p-724nd5ouro, p-sr2f5prpnl, p-izacbgl3ou, p-yiowsownsw, p-522xoxmaqm, p-nr4c6h5oz2, p-6rrwwlke77, p-r3qqgwtcai, p-52uy2agwoq, p-mqxnwwhnf4; discussions ds-pr6dpmhutx (open), ds-dprl34qtmj (open); ready plans 261207-1357, 261205-1709, 261205-2218. Both ready-plan holds and the measure p-mqxnwwhnf4 are for the shaper to settle with the owner.

2026-12-12, plan 261207-1719-speed-stability-umbrella: this umbrella plan is done; every row of its discussion §7 shows its disposition (reports/closing.md); landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
