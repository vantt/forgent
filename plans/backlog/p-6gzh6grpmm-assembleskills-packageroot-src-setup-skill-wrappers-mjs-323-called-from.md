---
id: p-6gzh6grpmm
title: "`assembleSkills(packageRoot)` (src/setup/skill-wrappers.mjs:323, called from…"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

`assembleSkills(packageRoot)` (src/setup/skill-wrappers.mjs:323, called from materializeSkillsIntoProject) silently reverts any hand-edit to `.agents/skills/**` back to whatever `core/skills/**`+`domains/*/skills/**` renders, as a side effect of running `npm test` -- confirmed live, reproduced twice in the same session (2026-08-21). Root cause: `test/setup/doctor-fresh-run.test.mjs` ('fresh external project reaches expected fgos doctor state after init + setup') exercises real `fgos init`/`fgos setup`, which calls `materializeSkillsIntoProject(packageRoot, targetRoot)` -> `assembleSkills(packageRoot)` with a single argument, so `targetAgentsSkills` defaults to `packageRoot/.agents/skills` -- and `packageRoot` resolves to the REAL dev checkout running the test, not an isolated temp copy. Concrete repro: hand-edited `.agents/skills/fgos-routing/SKILL.md` directly (following the item's own declared footprint), committed it, then ran the full `npm test` suite -- the edit was silently reverted in the working tree with no error, no warning, twice in a row. Real cost: anyone doing skill-prose work who follows a footprint pointing at `.agents/skills/**` instead of the true `core/skills/**`/`domains/*/skills/**` source loses their work silently the next time anyone runs the full test suite in that same worktree -- the drift-guard test's own comment (test/setup/skill-wrappers.test.mjs, near 'assembleSkills output matches the committed .agents/skills byte-for-byte') already names this exact failure mode ('a hand-edit to .agents/skills/ would pass every other test and get silently reverted by the next npm run build:skills') but nobody connected that a routine `npm test` run triggers the identical side effect via doctor-fresh-run.test.mjs, not just an explicit `npm run build:skills`. Candidate fixes to weigh at discovery: (a) doctor-fresh-run.test.mjs should target a genuinely isolated packageRoot (a temp copy of this repo, or a stubbed materializeSkillsIntoProject) instead of the real dev checkout it happens to be running from; (b) materializeSkillsIntoProject's best-effort assembleSkills(packageRoot) call should never target a live dev checkout's own working tree as a side effect of an unrelated doctor/setup flow test. Related but distinct from tsk-5b5 (a different concurrent-load flake in the same skill-wrapper generation area).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5hz
old status: todo
kind: bug
deps: none
refs: none
