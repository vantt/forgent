---
id: p-tduwtwcsgu
title: A plan's host step passes can-i and the plan check, then the head request door refuses it (run --unit)
status: proposed
area: session-host
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-rjag@fg-server
---

# Why

`fgos can-i run --unit <file> --worktree <path>` answers allow for a lead and for the supervisor, because it reads only the verb's row, but the request door refuses the same argv with `flag-not-forwarded:--unit` by design (head-request.v1.json: a unit file or `--verify` would run a shell command outside the head's cage). A planner that follows the rule and checks its host steps with `can-i` therefore writes a step no head can run, and the plan stops mid-run. Seen 2026-12-29 on plan 261229-2303-faster-verify-by-better-test-selection, phase 3; phase 11 has the same step.

# Done when

`fgos can-i` answers deny, naming the flag, for an argv whose flags the head request frame does not carry, from the same flag list the door uses; a test asks both for the same argv and gets the same decision.

# Notes

Flag list: `frame_flags` in apps/fgos/src/routing.rs. The refusal itself is intended and stays; only the answer of `can-i` is wrong. Related: p-uakc3mczcz.
