---
id: p-j2xqktybbx
title: "Windows: strays a test run started are found and stopped by directory"
status: proposed
priority: P3
area: process
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

The process door cannot scan processes on Windows, so scripts/run-tests.mjs stopStrays returns nothing there: a fixture child a test never stopped, still running inside the run's temp dir, is neither named nor stopped, and the run's directory removal can fail on its open handles. Linux and macOS name and stop such a stray and fail the run.

# Done when

On Windows stopStrays names and stops a process whose executable or working directory is inside the run's temp dir, through the process door, and the two run-tests cases about strays run there instead of being skipped.

# Notes

Named gap 'stray-scan' in test/cli/helpers/windows-gaps.mjs. Raised by the windows-ci-green plan, test-runner phase.
