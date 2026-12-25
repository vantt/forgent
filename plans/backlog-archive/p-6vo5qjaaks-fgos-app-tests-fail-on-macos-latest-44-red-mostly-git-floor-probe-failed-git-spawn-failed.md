---
id: p-6vo5qjaaks
title: "fgos app tests fail on macos-latest: 44 red, mostly git-floor-probe-failed git-spawn-failed"
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

`cross-os (macos-latest)` fails the `cargo test` step with `test result: FAILED. 606 passed; 44 failed` in the `apps/fgos` crate on main 3e6e9ca6ae (wiring::doctor::git, doctor::identity, run_supervisor, gateway_control, unit_run_host, uninstall, supervision, session_write_publish and others). Representative cause: `fgos run must run inside a git repository (cwd: /private/var/folders/.../tree): git-floor-probe-failed: git-spawn-failed`.

# Done when

The macOS fgos tests pass, or each failure is classified and recorded (with a reason for each skip).

# Notes

Not compared with an earlier macOS run, so a regression cannot be excluded. Nearest rows p-jjusaqtge3 (git-spawn-failed on macOS) and p-zsy3fmbcpd (Work and the Event Store refuse on macOS) do not name this failure set. Diagnosis: plans/reports/general-purpose-261211-1057-ci-main-3e6e9ca6ae-diagnosis.md item 5.
