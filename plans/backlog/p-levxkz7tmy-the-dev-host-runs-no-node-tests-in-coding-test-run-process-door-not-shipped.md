---
id: p-levxkz7tmy
title: The dev host runs no Node tests in coding test run (process-door-not-shipped)
status: proposed
area: coding-domain
workType: task
created: 2026-12-23
createdBy: agent:claude-z3j3@fg-server2
---

# Why

npm run fgos:dev -- coding test run runs the Rust tests and then skips every Node test with process-door-not-shipped, so working-tree code cannot be proved through the dev door.

# Done when

coding test run through fgos:dev runs the affected Node tests, or refuses the whole run by naming the missing door.

# Notes

Seen while adding the plan reality-check rule. Friction signature dev-host-test-run-no-process-door.
