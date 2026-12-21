---
id: p-ligpzmuzqz
title: The release recipe runs tests with TMPDIR=/var/tmp/r and fails before any test when that directory is missing
status: proposed
area: release
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-imjt@fg-server
---

# Why

On 2026-12-21 fgos release run on fg-server (ticket c-3105463-1797822570190) answered checks-failed after 3m39s with no test run: run-tests stopped at mkdtemp /var/tmp/r/fgos-test-spy-XXXXXX, ENOENT. A missing temp directory reads as a red release and stops releasing.

# Done when

A release on a machine without /var/tmp/r runs its tests (the recipe or run-tests creates the directory or uses one that exists), and an environment failure before any test is reported as such, not as checks-failed.

# Notes

Supervisor help event 051b7dc8f7becc6e; log .fgos/runtime/head-tickets/supervisor-probe/c-3105463-1797822570190.log on fg-server.
