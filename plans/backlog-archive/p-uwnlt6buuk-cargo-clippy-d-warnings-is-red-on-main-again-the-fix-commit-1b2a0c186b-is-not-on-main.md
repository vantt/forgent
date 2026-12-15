---
id: p-uwnlt6buuk
title: cargo clippy -D warnings is red on main again; the fix commit 1b2a0c186b is not on main
status: wontfix
statusC: dropped
priority: P1
area: process
workType: task
created: 2026-12-13
createdBy: supervisor:fgos-m5qp@fg-server2
---

# Why

Trunk red blocks every plan's closing gate and every release check. The secretary reported (2026-12-13) that clippy is red on main and that commit 1b2a0c186b carries the fix, but that commit is not reachable from main in this checkout.

# Done when

cargo clippy --workspace -D warnings passes on main, with 1b2a0c186b (or an equivalent fix) landed through the land door.

# Notes

Order from the secretary, 2026-12-13: owner is a fix lead who cherry-picks 1b2a0c186b onto main. Same order raised p-egzfva5zkx (gateway_control ETXTBSY flake, blocks every release) to P1, but that row is not in the work-item record yet (held behind the phase-13 load of plan 261125-2137), so its priority could not be set.
