---
id: p-hp7nru5cwz
title: Committed .fgos/config.yaml lags core/config-standard, so a regeneration dirties the main checkout and blocks lands
status: proposed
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
