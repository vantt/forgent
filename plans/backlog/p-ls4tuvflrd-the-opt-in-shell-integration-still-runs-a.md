---
id: p-ls4tuvflrd
title: The opt-in shell integration still runs a project's own `.fgos/installation/bin/fgos`
status: done
priority: P2
area: packaging-distribution
created: 2026-11-09
---

# Why

`scripts/fgos-shell-integration.sh` (sourced by hand from a source checkout's rc file) resolves tier 0 to `$root/.fgos/installation/bin/fgos` and runs it when its real path stays under `.fgos/installation`; a cloned repository can commit that file with its exec bit. The `fgos` launcher on PATH stopped doing this on 2026-11-09.

# Done when

Tier 0 runs the release the machine store holds for the project's activation (the launcher's rule: strict digest, absolute state root) or is removed, and a committed shim is refused with one test in `test/scripts/fgos-shell-integration.test.mjs`

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 5, landed at fe2d6f13e1 (2026-12-04). Tier 0 of `scripts/fgos-shell-integration.sh` now runs the release the machine store holds for the project's activation, by the launcher's rule (status `ready`, a strict `sha256:` digest, an absolute state root), or nothing; a shim committed under `.fgos/installation` is never executed and falls through to the next tier. `test/scripts/fgos-shell-integration.test.mjs` proves the activated release run and the committed-shim refusal.
