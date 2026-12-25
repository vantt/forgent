---
id: p-ubm2sm2w6d
title: controller_launch test fails ETXTBSY (Text file busy) under load
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Trunk flake reported 2026-12-13 by plan 261213-0816-land-and-run-fail-early-visible: packages/run-supervisor/rust/tests/controller_launch.rs:772 launch_path_builds_scoped_and_plain_commands_and_binding_carries_failure_domain fails ETXTBSY under load; it failed land c-7841-1797168655483 after 55 minutes.

# Done when

The test writes and executes its binary so that ETXTBSY cannot occur, reusing the shared retrying runner if one exists, and passes in a land gate under load.

# Notes

Related rows on the same failure class: p-5hfbb6fdwk, p-egzfva5zkx, archived p-mepuhdcxuy (copies of an ETXTBSY-retrying runner).
