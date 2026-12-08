---
id: p-vqwpkam4be
title: "Flake: \"ending a confined run leaves no process, whether it ignores SIGTERM or forked a setsid child\" in test/scripts/mailbox-live-confined.test.mjs leaves a pid behind (tests, priority medium)"
status: proposed
priority: P2
area: agent-mailbox
created: 2026-12-07
createdBy: supervisor:fgos-isz5@fg-server2
---

# Why

Release run c-3840904-1796662049165 on main c406043470 failed npm test on it (not ok 3723, run-trap: expected [] got [1183728], line 292), while release check c-11345 on the same commit passed. A red full suite holds every release. It is a different case from the pair-test flake p-wwegrs5c6e in the same file.

# Done when

The case passes in 20 consecutive full-suite runs under release load, or the cause is proven and fixed with no proof weakened.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3840904-1796662049165.log (machine-local).
