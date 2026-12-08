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

2026-12-08: done on the integration branch `stabilize-install-and-other-projects/w1` in fbaef87698 and a326d8bdbb: unit rendering takes string paths and the target platform's rules, and the portable cases in `timer.rs` run on every host without `cfg(unix)`.
