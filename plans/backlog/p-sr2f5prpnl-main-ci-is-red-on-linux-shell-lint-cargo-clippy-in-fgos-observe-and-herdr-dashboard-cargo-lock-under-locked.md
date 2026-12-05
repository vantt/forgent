---
id: p-sr2f5prpnl
title: "Main CI is red on Linux: shell-lint, cargo clippy in fgos-observe, and herdr-dashboard Cargo.lock under --locked"
status: proposed
priority: P1
area: platform-foundations
created: 2026-12-05
createdBy: supervisor:fgos-2nve@fg-server2
---

# Why

Main CI run 47496882529 (land stabilize-land-heads-units/p08, 2026-12-05) failed on Linux jobs shell-lint, cargo (workspace) clippy in fgos-observe and cargo test --locked (herdr-dashboard), independently of plan 261204-2320. Run 47496135175 (land agent-shell-pinned-bash/p02) also failed. A red main hides new regressions from every lane's land.

# Done when

The first main CI run after the fix passes shell-lint, cargo (workspace) and cargo test --locked (herdr-dashboard) on Linux.

# Notes

Reported by the 2320 lead in supervision event ee8a0fd649a417b0. shell-lint is the shellcheck step added by plan 261204-1306 phase 2; check whether that plan's phase 6 already covers it before planning that part separately. macOS and Windows leg failures are separate rows the secretary opens (phase 8 criterion 8).
