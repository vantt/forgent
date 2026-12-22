---
id: p-ydahg7epbc
title: "Windows: a script cannot stand in for a program, so the fake hosts and shims of the hook, root-guard and instruction tests wait on a real executable form"
status: proposed
priority: P2
area: distribution
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On Windows spawn runs only .exe: a .mjs or extensionless sh script given as a host or shim answers EFTYPE or ENOENT. Tests of the pre-commit root guard, the generated omp and pi extensions and the instruction projection build use a script as FGOS_HOST_BIN or as the project shim. The shipped Windows shim is fgos.cmd, which the generated omp and pi extensions do not spawn either (they spawn the extensionless sh shim), so those two agents' hooks do not run on Windows.

# Done when

The generated omp and pi extensions start the Windows shim form (fgos.cmd through a shell, or the exe) and the fake-host cases run against a Windows executable stand-in; the named gap script-executable is deleted from test/cli/helpers/windows-gaps.mjs and its tests pass on Windows.

# Notes

Gap name script-executable in test/cli/helpers/windows-gaps.mjs. Tests: test/e2e/root-file-guard-hook.test.mjs, test/setup/agent-hooks.test.mjs (omp, pi), test/setup/instruction-projections.test.mjs. Generator: packages/distribution/rust/src/agent_hooks.rs (spawnSync of the shim).
