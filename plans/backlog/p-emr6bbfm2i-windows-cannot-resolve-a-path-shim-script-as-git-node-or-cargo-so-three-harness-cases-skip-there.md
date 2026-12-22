---
id: p-emr6bbfm2i
title: Windows cannot resolve a PATH-shim script as git, node or cargo, so three harness cases skip there
status: proposed
priority: P3
area: host-runtime
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

Some tests stand a shim script in front of git, node or cargo on PATH to record child spawns or to stand in for cargo. A Windows spawn resolves a bare program name to a .exe only, so a script shim is never found. The cases skip through a named gap helper.

# Done when

The harness records spawned children and the fgos:dev door runs with a stub cargo on Windows (for example with .exe stand-ins), the helper entry 'path-shim' in test/cli/helpers/windows-gaps.mjs is deleted and every test tagged by it passes on windows-latest.

# Notes

Gap helper: test/cli/helpers/windows-gaps.mjs. Tagged tests: test/rust-host/harness.test.mjs (child process evidence, injected child divergence), test/rust-host/help-routes.test.mjs (fgos:dev door). Source plan: 261220-1626-windows-ci-green phase 6.
