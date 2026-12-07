---
id: p-ufhofv22m3
title: "Fewer than half of unit runs succeed and failover does not reach a route that works: review unit run reliability inside the stabilize plan (runner, priority high; owner 2026-12-04)"
status: proposed
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

Run results since 2026-11-28 across all capabilities (fgos metrics runs --since 2026-11-28, from lead:SUPERVISOR): claude ok 416 of 574 (blocked 104, inconclusive 26, exec_failed 20); deepseek ok 89 of 364 (exec_failed 229); gemini ok 33 of 424 (provider_limited 216, exec_failed 150); glm 0 of 28. Fewer than half succeed overall. The work got done mostly by failing over to claude, and on 2026-12-04 gemini was never bound and deepseek ran to its timeout, so failover never reached claude. The owner ordered the reliability of unit runs reviewed inside the stabilize plan.

# Done when

A report with evidence answers four questions and each answer is applied or opened as its own row: (a) why gemini is provider_limited or never bound while agy-tetcu72 works by hand; (b) why deepseek and glm fail (p-atqxw6gly4 covers deepseek); (c) what claude 'blocked' (104 runs) means and whether it is a real failure; (d) failover: a slow route fails fast so the next route gets the unit, and the lane pool does not refuse a whole wave. After the fixes, the same metrics over a later window show a higher ok rate per route.

# Notes

Owner order 2026-12-04 14:2x in the supervisor's chat, relayed by lead:SUPERVISOR. Part (b) for deepseek is p-atqxw6gly4; the gemini model-table row is p-xfydaawll4 (its stale-name cause is ruled out); the open question on the route is q-ndntnkx57f, answered A (claude first). Related done rows: p-3jtwwzchjl, p-n7k252st2o, p-2gucjbaqev. Place inside the stabilize plan (ds-mqxkeqf44j).

Phase 17 fixes landed at 7c5e531e23 and f25bdca28e (live units in reports/phase-17-report.md). Open on criterion 18: a higher ok rate per route over a later window after release 069465880f.

Plan 261205-1653 (2026-12-07): fgos metrics runs after 2026-12-05 07:47Z: 146 ok of 311 (47%; claude 141/221, deepseek 5/63, glm 0/27); the two days before: 238 of 516 (46%). No improvement yet.
