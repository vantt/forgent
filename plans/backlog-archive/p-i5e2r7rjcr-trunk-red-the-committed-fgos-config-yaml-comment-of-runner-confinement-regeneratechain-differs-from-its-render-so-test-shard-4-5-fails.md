---
id: p-i5e2r7rjcr
title: "Trunk red: the committed .fgos/config.yaml comment of runner.confinement.regenerateChain differs from its render, so test shard 4/5 fails"
status: wontfix
statusC: dropped
priority: P1
area: config
workType: task
mergedInto: p-ul4fzg7m7f
created: 2026-12-15
createdBy: supervisor:fgos-24hg@fg-server2
---

# Why

test/config/committed-config-render.test.mjs fails in CI on v0.2.0-rc.30 (a9e746f231), run 49489236915: the @fgos:doc line of runner.confinement.regenerateChain (line 278) is stale. It is the only failing test of that shard, and it makes the suite job of every release red.

# Done when

The committed config matches its render on main and test/config/committed-config-render.test.mjs passes in CI.

# Notes

The test names the repair: run fgos config refresh-docs and commit .fgos/config.yaml. The key was added by ff50fcb719 and its default changed around 4745976c30; that this change caused the drift is inferred from the key name, not bisected.
