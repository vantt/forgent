---
id: p-zuw4pmzwxq
title: The release build ships the node addon without compiling it, so an addon change fails late with git-addon-unavailable
status: proposed
priority: P1
area: distribution
created: 2026-12-05
createdBy: supervisor:fgos-i5j2@fg-server2
---

# Why

scripts/build-rust-distribution.mjs copies target/release/libfgos_node_addon.so as found instead of building it. A release built after an addon change, with only -p fgos -p fgctl compiled, fails late with git-addon-unavailable (combined addon ABI mismatch: writeScope too old). Seen at 22:45 on 2026-12-05 after 32dd5f445c; the release was fixed by also building -p fgos-node-addon. Each such failure costs a full release cycle.

# Done when

The release build compiles the addon it ships, or checks that the addon matches the source and fails first with a clear message naming the addon; one proof shows a stale addon is refused before packaging.

# Notes

Reported by the lead of plan 261205-0611 through supervisor event 7e0b217743fce716. Related: p-5dp7ira76a, p-lw2ozhscp5.
