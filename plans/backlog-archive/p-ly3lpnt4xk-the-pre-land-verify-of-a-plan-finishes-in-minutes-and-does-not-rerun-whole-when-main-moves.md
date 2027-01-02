---
id: p-ly3lpnt4xk
title: The pre-land verify of a plan finishes in minutes and does not rerun whole when main moves
status: done
statusC: done
area: runner
workType: task
source:
  - discussion:ds-manamp7ukt
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015 on 2026-12-27: coding verify before land took 57 minutes, main had moved 54 commits, and the second run took 45 minutes while holding the machine-wide full-suite lock and competing with other sessions' cargo test runs. The plan landed at 12:07, about 1 hour 45 minutes after the first verify started.

# Done when

Where the time of a pre-land verify goes is measured, and a main that moved during a verify costs only the checks its new commits can affect.

# Notes

Lock visibility for unit verify is a separate row, p-lnlk35xagy.

Measured 2026-12-29 13:20 on fg-server2 from the head tickets since 27/12: 19 `coding verify` runs with check data took 14.1 h of wall time, 11 of them red. The checks themselves account for 8.7 h; the other 5.4 h (38%) appear only in runs with a red check (21 to 54 minutes each, clean runs 0), which points at the rerun of the red check at the branch point in a fresh checkout. The red names that recur are `alpha` and `beta` (not tests, p-ytwruswjbk), the confined-click test (SUN_LEN, p-dsitfzygc6) and a timing test of message_bus_notice. The land door itself is not the cost: 68 lands took 0.4 h in all. Release time was not measured.
