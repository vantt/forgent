---
id: p-z5qjzipe52
title: "No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30"
status: proposed
priority: P1
area: packaging-distribution
workType: task
goal: p-tspf3xe4qr
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-tlov@fg-server2
---

# Why

gh release list on 2026-12-15 shows v0.2.0-rc.21 (2026-12-10) as the newest release, while tags rc.22 to rc.30 exist and the Release workflow run of each ended failure. In run 49489236915 (rc.30) the publish job was skipped. A project that installs fgOS from GitHub therefore stays on rc.21, and nothing reported it: the fix of each new rc is believed shipped when only this machine activates it.

# Done when

The Release workflow of a new tag ends success and the release is listed on GitHub, and a tag whose Release run fails is reported to a head without anybody looking.

# Notes

Failed jobs of rc.30: assets (x86_64-pc-windows-msvc), step External consumer proof, row p-n7d7akmonw (P2, also red on rc.22, rc.26 and rc.29); cross-os macos-latest, 44 tests of the fgos bin, row p-6vo5qjaaks; cross-os windows-latest, the fgos test binary does not compile (E0433 cannot find unix in os, E0599 Permissions::from_mode), related row p-nmhwjv5ymw; test shard 4/5, the config comment test, its own row. Only rc.22, rc.26, rc.29 and rc.30 were opened job by job. Which failed jobs actually gate publish was not checked in the workflow file.
