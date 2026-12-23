---
id: p-uvb6zjvyaa
title: The mutation census goes stale whenever a skill file changes without regenerating it, and nothing catches it before main
status: proposed
area: git
workType: task
created: 2026-12-23
createdBy: agent:claude-6he6@fg-server
---

# Why

2026-12-22: test/setup/git-mutation-census.test.mjs failed on main with 'mutation census was not built from this payload: core/skills/fgos-coach/SKILL.md' (packages/git/contracts/mutation-census.v1.json). Plans 1329 and 1406 had to regenerate it; the next skill edit will break it again.

# Done when

A skill change that alters the census payload is refused or regenerates the census in the same change, before it reaches main.

# Notes

Related closed row: p-fbk5t3w4it.
