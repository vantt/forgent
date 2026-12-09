---
id: p-vhofak3qik
title: Managed timer rendering is not host-independent (packaging, priority low)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

`timer.rs` documents that both platforms' units are rendered and tested on any host, but the paths and the unit label hash come from host `Path` operations, so five tests only hold on Unix hosts.

# Done when

Rendering takes the target platform's path rules; the five tests run on every host.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

2026-12-09, plan 261205-1709-stabilize-install-and-other-projects: Fixed: systemd and launchd units render from string paths with the target platform's rules; the portable cases run without `cfg(unix)` (fbaef87698, a326d8bdbb). Gate green: `c-23790-1796780005420` on main `2c9a355890`.
