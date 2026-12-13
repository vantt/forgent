---
id: p-otpdw3e34p
title: fgos setup's skill-wrapper generation (generateWrapperContent, src/setup/skill-wrappers.mjs) threw…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos setup's skill-wrapper generation (generateWrapperContent, src/setup/skill-wrappers.mjs) threw once under concurrent load: 'generateWrapperContent: source has no YAML frontmatter block (---...---) to copy'. Confirmed live on tsk-4oq (2026-08-20): a full npm test run (3750 tests) showed one failure, test/setup/claude-code-hooks.test.mjs's 'fgos setup wires the dispatch-decide PreToolUse hook and reports it in the envelope' -- exit code 1, this exact AssertionError. Re-run of that single test in isolation seconds later passed cleanly, confirming it is a real, load-dependent flake, not a permanent regression. That test spawns a real fgos setup subprocess in a fresh isolated tmp cwd, but FGOS itself resolves relative to the test file's own import.meta.url (this same worktree's bin/fgos.mjs), so generateAllSkillWrappers reads THIS worktree's own .agents/skills/*/SKILL.md files as its source for frontmatter -- ruling out simple cross-worktree contamination (each git worktree is its own isolated checkout). The machine had several other concurrent Claude Code sessions/worktrees running their own npm test/fgos setup-equivalent flows during this window (confirmed via ps aux). Root cause not yet pinned down -- two live hypotheses, neither confirmed: (a) node --test's own intra-run parallelism (multiple test files executing concurrently within ONE npm test invocation) has some OTHER test in the same run mutating a shared, non-isolated path that this test's own generateAllSkillWrappers call also reads, racing on a partial write; or (b) a genuinely malformed source skill file exists on disk in this worktree that only sometimes gets hit depending on directory-read ordering. This matters beyond CI flakiness: generateWrapperContent's underlying mechanism (materializeSkillsIntoProject) is also the real path fgos setup takes for an EXTERNAL project, so if the concurrency gap is real (not just a test-fixture artifact), any team running fgos setup/fgos doctor --fix concurrently across multiple onboarding sessions could hit the same failure in production. Scope for discovery: reproduce deliberately under controlled concurrent fgos setup/generateAllSkillWrappers calls against the same skill-source tree; determine whether node --test truly runs test files in parallel by default in this repo's own config and whether that explains the race; check whether every .agents/skills/*/SKILL.md in this worktree genuinely has a valid frontmatter block (rule out hypothesis b directly).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5b5
old status: todo
kind: bug
deps: none
refs: none
