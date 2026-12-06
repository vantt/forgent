---
id: p-33ekaafjer
title: fgos release check on a branch tip that edits a skill source fails the skill drift guard, because land.regenerate rebuilds .agents/skills only at land
status: proposed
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
