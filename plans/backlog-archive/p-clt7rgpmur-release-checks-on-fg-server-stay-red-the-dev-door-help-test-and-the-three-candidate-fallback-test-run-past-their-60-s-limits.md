---
id: p-clt7rgpmur
title: "Release checks on fg-server stay red: the dev-door help test and the three-candidate fallback test run past their 60 s limits"
status: done
statusC: done
area: host-surface
workType: task
ceiling: execute
created: 2026-12-23
createdBy: supervisor:fgos-3vvi@fg-server
---

# Why

Two release runs on 2026-12-23 (tickets c-4058410-1797996318629 and c-1927898-1797998918565) ended checks-failed in the Node suite and installed nothing, so no checked release can reach fg-server. 'fgos --help --json through the fgos:dev door is the whole manifest' (test/rust-host/help-routes.test.mjs) failed in all four passes, including both second passes that rerun only the red files: its spawnSync has a 60000 ms timeout and returns a null status after 76 to 85 s. 'a fallback runs along a chain of three candidates, one pane each' (test/run-supervisor/terminal-fallback.test.mjs) failed in three of the four passes, waiting 60000 ms for the brief typed at the pane. A release was activated by hand without checks the same morning.

# Done when

The cause of each overrun is named from a measurement (for example whether the dev door compiles inside the 60 s, or the disk is saturated), both tests pass in a release run on fg-server while asserting the same behaviour, and one fgos release run on fg-server reaches released or fails only for another named reason.

# Notes

Cause not proven. During the second run a lead's cargo test --workspace ran beside the release and disk IO pressure was about 90 percent, but the dev-door test failed in the first run too. Logs: .fgos/runtime/head-tickets/supervisor-forgent/<ticket>.log on fg-server. The third red, 'concurrent dev consumers with distinct Cargo targets', passed in both second passes and is row p-eodxgovb4e. Same family: p-hmx2bqbepf (its notes mention the fallback test), p-eylbr3t7hn.
