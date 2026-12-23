---
id: p-hajxjxbhzu
title: "A session-rotation hook test fails in every linked worktree with: the project has no name"
status: done
statusC: done
priority: P2
area: session-host
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-x2in@fg-server2
---

# Why

The test wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context passes in the main checkout but fails in any linked worktree, including a clean worktree of origin/main, with the error 'the project has no name'. Seen on 2026-12-16 while landing fix/land-status-deadline: it made the affected-test run exit red although the branch does not touch that file. A red that depends on where the test runs hides real failures and costs each lead a baseline probe.

# Done when

The test gives the same result in the main checkout and in a linked worktree, either because the project name is found from the worktree's own context or because the test builds the name it needs itself, and the affected-test run is green for a branch that does not touch the hook.

# Notes

Baseline evidence: origin/main in a fresh detached worktree fails the same way, so this is trunk red, not caused by the land. Copying .fgos/config.yaml into the worktree did not fix it.
