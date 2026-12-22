---
id: p-gpqxbct52x
title: "On Windows the doctor's agent hook rows fail after a plain fgctl init: the shim probe starts the sh launcher, which a Windows spawn cannot run"
status: proposed
priority: P3
area: distribution
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

After `fgctl init` on windows-latest `fgos doctor` fails dispatch-decide-hook-wired, codex-hook-wired, agy-hook-wired, omp-hook-wired and pi-hook-wired with "local shim not runnable (dispatch-decide: exit-null)", and agent-shell-pinned with "no bash on PATH". The probe (packages/distribution/rust/src/agent_hooks.rs, probe_once) runs project_shim_path(root), the extensionless sh launcher, and a Windows spawn runs only an executable image; the init also writes the fgos.cmd launcher the probe never tries. So a Windows project never reads Ready after init, and the closing-block cases that need a green doctor cannot hold there.

# Done when

On windows-latest a project initialised by fgctl reads every agent hook row and agent-shell-pinned green (the probe runs the launcher the platform can start, and the shell pin finds a bash), and the entry 'hook-shim-probe' in test/cli/helpers/windows-gaps.mjs is deleted with test/rust-host/closing-block.test.mjs running green there.

# Notes

Named gap of the Windows CI plan (phase 6), measured on scratch run 50663786129 (doctor rows of a fresh init). project-fgos-launcher also fails in the closing-block fixture, which puts the POSIX launcher body on PATH. Tagged tests: the three init cases of test/rust-host/closing-block.test.mjs.
