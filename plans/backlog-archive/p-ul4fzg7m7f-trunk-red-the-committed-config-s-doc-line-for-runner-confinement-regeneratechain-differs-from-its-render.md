---
id: p-ul4fzg7m7f
title: "Trunk red: the committed config's doc line for runner.confinement.regenerateChain differs from its render"
status: done
statusC: done
priority: P1
area: config
workType: task
created: 2026-12-15
createdBy: supervisor:fgos-l5ix@fg-server2
---

# Why

test/config/committed-config-render.test.mjs fails on main in CI run 49486654358 (commit d703a99ece, test shard 4/5) and reports one drifted line: runner.confinement.regenerateChain (line 278 of .fgos/config.yaml). It fails the whole ubuntu test job, so every plan measures its closing gate against a red trunk. The key was switched on in .fgos/config.yaml by ff50fcb719 (2026-12-15) and its doc line was not rendered again.

# Done when

test/config/committed-config-render.test.mjs passes in CI on main, with only @fgos:doc lines of .fgos/config.yaml changed and every value and @fgos:why line kept.

# Notes

Owner: the lead that takes this row; it fits the fast lane. The test names the repair: run `fgos config refresh-docs` and commit .fgos/config.yaml. For the supervisor persona, `fgos can-i config refresh-docs` answers ask (no row matches), so it was not run on the wake that opened this row. Reported by the lead of plan 261213-0816-narrow-test-evidence, whose files do not cause it.
