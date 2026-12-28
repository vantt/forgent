---
id: p-ly3lpnt4xk
title: The pre-land verify of a plan finishes in minutes and does not rerun whole when main moves
status: proposed
area: runner
workType: task
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015 on 2026-12-27: coding verify before land took 57 minutes, main had moved 54 commits, and the second run took 45 minutes while holding the machine-wide full-suite lock and competing with other sessions' cargo test runs. The plan landed at 12:07, about 1 hour 45 minutes after the first verify started.

# Done when

Where the time of a pre-land verify goes is measured, and a main that moved during a verify costs only the checks its new commits can affect.

# Notes

Lock visibility for unit verify is a separate row, p-lnlk35xagy.
