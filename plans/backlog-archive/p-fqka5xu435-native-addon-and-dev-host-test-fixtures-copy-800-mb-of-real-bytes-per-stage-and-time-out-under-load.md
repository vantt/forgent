---
id: p-fqka5xu435
title: native-addon and dev-host test fixtures copy ~800 MB of real bytes per stage and time out under load
status: done
statusC: done
priority: P2
area: distribution
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

test/distribution/native-addon.test.mjs and test/rust-host/dev-host.test.mjs stage the real addon and host binaries (~800 MB) per case; under load the file hits the 600 s per-file limit and dev-host cases hit 20-30 s timeouts, on main as well as on branches.

# Done when

Both files use small stub bytes where the behaviour does not need the real binaries and pass within their limits on a loaded machine.

# Notes

Found in plan:261218-1525-land-gate-failure-causes phase 3 (p-v3lldourz3); friction test-flake-under-load.
