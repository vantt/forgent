---
id: p-gbzj352wiu
title: 16 run-supervisor tests ran out of their wait in one release check on a busy machine, so the release was refused
status: proposed
area: run-supervisor
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-d4jd@fg-server2
---

# Why

Release ticket c-603279-1797991911033 on fg-server2 (2026-12-23, 41 minutes) ended checks-failed. 14 head_request tests and 2 supervise_terminal_fake_herdr tests panicked on a wait that ran out: 'the release run did not settle', 'the check step never started', 'holder never entered check', 'timed out waiting for 2 things typed at the pane'. The load average was 25 to 47, because four worker lanes were building at the same time. Six of the 16 were run again alone from the same test binary and all passed; the other ten were not run again. packages/run-supervisor has no commit since the last good release. A project loses a whole release run each time this happens.

# Done when

These tests wait on an event or on a bound that allows for a loaded machine, and the run-supervisor test binary passes three times in a row while four worker lanes build.

# Notes

Load as the cause is inferred from the runs alone, not proven. The 17th failure of that ticket, the descriptor test, is fixed by p-4p463ojp5j. Serves goal p-nv73qllhlz. Related: p-quvc4z22xy (a hang in supervise_terminal_fake_herdr). Log: .fgos/runtime/head-tickets/supervisor-forgent/c-603279-1797991911033.log on fg-server2.
