---
id: p-ktnutm4m2f
title: "`familyOf` does not reduce a command given as a path: `/usr/bin/codex` is its own family instead of `openai` (runner, priority low; source: `plans/261115-2328-execution-read-door/reports/phase-261117-1351-erd-p01-executor-model.md`, backlog candidate 2)"
status: done
priority: P3
area: executor-model
created: 2026-11-21
---

# Why

Recorded as a `knownDefect` vector in `packages/execution/contracts/executor-model.v1.json`.

# Done when

`familyOf` reduces a path command to its basename before the lookup; the `knownDefect` vector becomes an ordinary passing vector.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 946c4542f3: family_of reduces a path command to its program (/usr/bin/codex is openai); knownDefect removed from executor-model.v1.json.
