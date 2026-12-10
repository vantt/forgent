---
id: p-sejldapfcy
title: A plan's land gate skips cargo test, so a Rust test can break main unseen until the full release check
status: done
priority: P2
area: supervision
created: 2026-12-03
createdBy: supervisor:fgos-spgd@fg-server2
---

# Why

Tier-3 commit 290f267ae3 (invocation-fault throttle) broke apps/fgos/tests/cli_tests.rs:3208; its land gates ran no cargo test, so main stayed red until tier-2's release check run 1 found it, costing a fix round and a gate rerun. Source: plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md, Process findings.

# Done when

A land that changes Rust sources runs the cargo tests that own the changed crates (or the land gate states which Rust proof it skipped and why), so a Rust test failure introduced by a land is refused at that land, not found by a later plan's release check.

# Notes

Raised by the tier-2 lead at plan close; recorded by the supervisor on 2026-12-03. Fixed by commit 908849d6b7, which added the cargo test land gate over the touched crates; nothing was built under this plan.
