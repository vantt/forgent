---
id: p-5bxagyhnws
title: a replaced rule file in core/instructions breaks the shipped-set tests on the first rebuild after its valid_to day
status: done
statusC: done
area: agent-context-engine
workType: task
created: 2026-12-29
createdBy: agent:claude-33tl@fg-server
---

# Why

Phase 14 of plan 261127-1003-h2-step2-core-write-door renamed the rule documentation-door to doc-writer-door and kept the old file as lifecycle: replaced with valid_to 2026-12-29, the day the new rule starts. valid_to is inclusive, so the compiled set holds both rules on 2026-12-29 and only the new one from 2026-12-30. The tests the_shipped_set_is_the_core_rule_units_of_this_tree (apps/fgos/src/wiring/start_context/worker.rs) and the repository_units test (packages/agent-context-engine/rust/tests/repository_units.rs) compare every file of core/instructions with core-rules.json, so the first `npm run build:skills` on or after 2026-12-30 makes both fail on the replaced file. Nothing in the repository has had a replaced rule file before.

# Done when

Both tests accept a core/instructions file whose lifecycle is replaced and whose valid_to is past as absent from the shipped set, while still failing on a live rule that is missing or stale; a rebuild on a date after valid_to passes; one test owns the rule.

# Notes

Found by the phase 14 agent on 2026-12-29. Both tests are outside the phase 14 footprint. Must land before 2026-12-30 builds, or the first rebuild after that day turns red.

Trunk is red on this since 2026-12-30 with no rebuild needed. The daily full run on fg-server2 at ee4a14a0b0 failed three tests, each again when rerun alone: the_shipped_set_is_the_core_rule_units_of_this_tree (core-rules.json is stale), and in test/setup/instruction-projections.test.mjs "this repository's tracked instruction projections are current" and "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy" (AGENTS.md managed instruction block stale). The likely cause of the two Node reds is the same expired documentation-door file, not confirmed by a render. So the fix also has to commit the output of `npm run build:skills` (core-rules.json, the AGENTS.md block and the compiled rule set), and both Node tests have to pass. Log on fg-server2: .fgos/runtime/scheduler/nightly-full-suite.log.
