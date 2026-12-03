---
id: p-ol7sca34qj
title: "`withKillTimeout` in `provider-credential-probe.mjs` searches PATH by hand"
status: done
priority: P2
area: dispatch-transport
created: 2026-11-21
---

# Why

It needs the resolved path of the program it starts, so it keeps its own walk beside `findExecutableOnPath` (`src/runner/paths.mjs`) and `isCommandAvailable`. It should resolve the path through `findExecutableOnPath` so one door answers where a program lives (the other private twin, in the confinement policies, went in the neutral-defaults change).

# Done when

One PATH walk for the runner and the probe; `rg` for a hand-written PATH loop in `src/runner` finds none.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 13afba10c9: the probe finds timeout through findExecutableOnPath; no hand PATH walk.
