---
id: p-oeoakl474h
title: "Windows: a test process that is terminated cleans its private temp dir"
status: proposed
priority: P3
area: process
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

Windows has no signals: a kill ends a process at once and no SIGTERM, SIGINT or SIGHUP handler runs, so test/helpers/process-tmp-root.mjs cannot remove its private root when its test process is terminated, and a SIGINT raised on itself ends the process instead of reaching a handler. The runner removes the whole per-run temp dir afterwards, so nothing outlives a run, but the helper's own signal contract holds on Linux and macOS only.

# Done when

A terminated test process on Windows removes its private root (a console control event or a job-object shutdown the helper can observe), and the three signal cases in test/scripts/run-tests.test.mjs run there instead of being skipped.

# Notes

Named gap 'signal-delivery' in test/cli/helpers/windows-gaps.mjs. Raised by the windows-ci-green plan, test-runner phase.
