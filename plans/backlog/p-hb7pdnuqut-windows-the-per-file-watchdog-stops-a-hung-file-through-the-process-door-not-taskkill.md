---
id: p-hb7pdnuqut
title: "Windows: the per-file watchdog stops a hung file through the process door, not taskkill"
status: proposed
priority: P3
area: process
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On Linux and macOS the watchdog signals a hung test file's tree by identity through the process door (a pid reused in between receives nothing). The door has no signal path for an arbitrary process on Windows, so the watchdog reads the process table through PowerShell and ends the tree with `taskkill /PID <pid> /T /F`, by pid. The case that holds the door's kill boundary open to prove the timeout is journalled before the kill cannot hook that path and is skipped there; the plain kill-the-tree case does run on Windows.

# Done when

The Windows watchdog stops a file's tree through the process door by recorded identity, and the paused-watchdog case in test/scripts/run-tests.test.mjs runs on Windows instead of being skipped.

# Notes

Named gap 'door-kill' in test/cli/helpers/windows-gaps.mjs. Raised by the windows-ci-green plan, test-runner phase.
