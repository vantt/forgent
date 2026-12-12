---
id: p-hp7nru5cwz
title: Committed .fgos/config.yaml lags core/config-standard, so a regeneration dirties the main checkout and blocks lands
status: done
priority: P2
area: config
created: 2026-12-05
createdBy: supervisor:fgos-c2nq@fg-server2
---

# Why

At 19:50 on 2026-12-05 something regenerated the cleanup: doc line of .fgos/config.yaml from core/config-standard/cleanup.yaml in the main checkout. The edit was never landed, so the work-pull shaper land was refused main-checkout-dirty-overlap, and the supervisor may not land .fgos/config.yaml (path-outside-grant). The line was later restored to the stale committed text, so the next regeneration repeats the block.

# Done when

The committed .fgos/config.yaml matches its render from core/config-standard, and a check in npm test or the land gate refuses a config-standard change that lands without its regenerated .fgos/config.yaml.

# Notes

Evidence: plans/reports/supervisor-261205-2214-wake-drain.md, help event 5d4a69286a1d5b9a, cancelled question q-xmspvxvbb4.

Repeat seen 22:15-22:25 on 2026-12-05 (help event 861611ab88bc0cb9): `fgctl upgrade` re-rendered the `@fgos:doc` lines of .fgos/config.yaml in the main checkout, which left the checkout dirty, so every land that writes config.yaml was refused main-checkout-dirty-overlap. `fgos land --paths .fgos/config.yaml` then answered land-paths-empty even though `git diff HEAD` showed the change. That is the same symptom as dropped row p-dcntoale6b, whose merge target p-gnx7adt4xt is done, so it is still open here. The workaround was to land branch chore/config-cleanup-docline (4e0031cba1).

2026-12-12, plan 261207-1719-speed-stability-umbrella: 2a5e56a3d4 and b23addd4e1: a stale committed .fgos/config.yaml is caught; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
