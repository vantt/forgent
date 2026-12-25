---
id: p-jsmjpfypeq
title: "Trunk red: supervision_verbs question-deadline test fails under load"
status: proposed
priority: P2
area: questions
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

apps/fgos/tests/supervision_verbs.rs a_full_tick_defaults_a_due_question_once fails even alone at load average 25: it sets a question deadline a few seconds ahead and the ask runs after it. plans_hold_a_ready_plan_of_another_machine fails under load and passes alone. Seen on branch plan/mcpf, not caused by it.

# Done when

Both tests pass in five consecutive whole-file runs of supervision_verbs at load average above 20, with the deadline expressed relative to the ask's own clock rather than wall time at setup.

# Notes

Found while landing 261218-1049-merge-consent-plan-footprint. Related flake rows: p-754tnyv3e3. Plan 261218-1525-land-gate-failure-causes may absorb it.
Gate c-24578-1798097094994 (2026-12-24, plan 261224-0717, tip 8e9b13134a) was red on this test and green in the branch-point rerun: ask refused 'deadline: must be later than now' (supervision_verbs.rs:476, 5 s deadline); the test is now named a_keeper_run_defaults_a_due_question_once_and_a_key_of_zero_defaults_none.
