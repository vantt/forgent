---
id: p-33ekaafjer
title: fgos release check on a branch tip that edits a skill source fails the skill drift guard, because land.regenerate rebuilds .agents/skills only at land
status: done
priority: P2
area: session-host
created: 2026-12-06
createdBy: lead:fgos-zunz@fg-server2
---

# Why

2026-12-06, plan 261205-2203-planner-binds-to-backlog-row: the lead's documented order (release check on the worktree tip, then the final land) went red on test/setup/skill-wrappers.test.mjs 'assembleSkills output matches the committed .agents/skills'. The branch edited domains/coding/skills/fgos-coding-planning/SKILL.md, and generated surfaces are never edited by hand: land.regenerate (npm run build:skills) rewrites them at land. So any phase that edits a skill source cannot get a green release check before landing; the lead had to land first and rerun the gate on a post-land branch (ticket c-298558 red, c-302821 green).

# Done when

A release check of a worktree tip that edits a skill or rule source is green when the only difference is what land.regenerate would rewrite: either the check runs land.regenerate on its check checkout before the tests, or the lead procedure names the post-land gate as the path.

# Notes

Evidence: .fgos/runtime/head-tickets/lead-forgent-261205-2203-planne-4a1ca/c-298558-1796517973718.log line 31591 (the only failure of 4697+ tests).

Same family, main checkout, 2026-12-09 (supervisor): the release suite on main went red at test/setup/instruction-projections.test.mjs:282 with a stale `instruction:repo:*:AGENTS.md` entry in `.fgos/installation/projections/ledger.json`. That ledger is gitignored per-machine state (.gitignore:45), so no land can carry its regeneration: every land that changes an AGENTS.md-producing source leaves main red until someone unconfined runs `npm run build:skills` in the main checkout (also seen 2026-11-19, p-vxmrnkpykj). It blocked every release and parked phases 3-4 of plan 261209-0854-land-and-disk-reliability (events 47d19f56575bed8f, 28b44c15d6dac14f; owner question q-z633e7ygbz). A fix should cover both cases: regenerate at land/activation, or stop the test judging per-machine state the trunk cannot carry. Related: p-yncm5wec4t.

2026-12-12, plan 261207-1719-speed-stability-umbrella: 2a5e56a3d4: a release check regenerates before its checks, so a skill-editing tip is green; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
