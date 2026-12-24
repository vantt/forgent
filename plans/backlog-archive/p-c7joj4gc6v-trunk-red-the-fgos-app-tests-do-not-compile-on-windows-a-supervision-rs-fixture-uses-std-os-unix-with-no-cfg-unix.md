---
id: p-c7joj4gc6v
title: "Trunk red: the fgos app tests do not compile on Windows, a supervision.rs fixture uses std::os::unix with no cfg(unix)"
status: done
statusC: done
priority: P2
area: supervision
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-l5ix@fg-server2
---

# Why

The job cross-os (windows-latest), step cargo test, fails on main in CI run 49486654358 (commit d703a99ece): E0433 cannot find `unix` in `os` at apps/fgos/src/wiring/supervision.rs:7850 and E0599 no `from_mode` on Permissions at line 7851. The fgos test binary does not build, so no fgos app test runs on Windows and any other Windows red is hidden. The block sets mode 0700 on the event store's lock directory in a parked-phase fixture.

# Done when

The fgos test binary compiles on windows-latest in the cross-os job, and the parked-phase fixture still sets its owner-only lock directory on Unix.

# Notes

Owner: the lead that takes this row; it fits the fast lane. Tests that fail at run time after it compiles belong to p-nmhwjv5ymw (56 of 502 red on windows-latest). Distinct from p-255ethjzzt and p-uaodratg6d (fgos-git) and p-6vo5qjaaks (macOS). Likely introduced by 1c036da5dd (2026-12-13), not confirmed by a run before it. Reported by the lead of plan 261213-0816-narrow-test-evidence.

2026-12-16: the Windows failure is wider than the fixture. Run 49762515772 (process-containment, containment windows-latest) on main 8381f776ab stops on 7 errors in the library fgos-session-host: `std::os::unix` with no cfg(unix) at packages/session-host/rust/src/placement.rs:9, rotation/handoff_writer.rs:290 and rotation/request.rs:9, and `mode` at placement.rs:59, rotation/handoff_writer.rs:293, rotation/request.rs:256 and :264. The host binary itself does not compile on Windows until these are fixed too.
