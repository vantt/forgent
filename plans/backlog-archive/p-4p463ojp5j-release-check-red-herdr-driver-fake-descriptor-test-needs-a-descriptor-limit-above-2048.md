---
id: p-4p463ojp5j
title: "Release check red: herdr_driver_fake descriptor test needs a descriptor limit above 2048"
status: done
statusC: done
priority: P1
area: terminal-control
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-hp5u@fg-server2
---

# Why

Release run c-444205-1797549072614 (trunk daeeea08aa, 2026-12-18) failed checks: packages/terminal-control/rust/tests/herdr_driver_fake.rs:398 commands_do_not_inherit_the_callers_descriptors panicked 'descriptor limit too low for this test: [200, 201, -1]' (F_DUPFD to 2048 refused). The supervisor shell has ulimit -n 524288, so the release window runs tests under a lower soft limit. The test was added 2026-10-23 (3619a0a7a1) and had passed earlier releases. Releases stop until this is handled.

# Done when

A release run's rust check passes this test: either the test raises its own soft RLIMIT_NOFILE up to the hard limit (or skips with a named reason only when the hard limit is below 2049), or the release window inherits a limit above 2048; the cause of the lower limit in this run is named.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-444205-1797549072614.log lines 19202-19282. Coordination event 13cc7aa76e7c69c6.

Evidence of 2026-12-23 (release ticket c-3423820-1797988747405, trunk checks-failed after 21 minutes, this test the only red one): the cause of the lower limit is the environment a head starts in. The run supervisors of the heads on fg-server2 (`fgos internal supervise`, started under one parent process) have a soft open-files limit of 1024 and a hard limit of 524288 in `/proc/<pid>/limits`; the release run is started by the head's supervisor, so its tests get 1024 and `F_DUPFD` to 2048 is refused. The hard limit is high enough for the test to raise its own soft limit. The red comes and goes because the change-based test selection does not run this crate in every release. It blocks every release whose selection includes `fgos-terminal-control`, now the one that plan 261222-1138 phase 6 waits for.
