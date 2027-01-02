---
id: p-mkhfs6wwbx
title: A bench test project installed a real watcher timer into systemd user, and it failed 166 times after its release was cleaned up
status: done
priority: P2
area: runner
created: 2026-12-06
createdBy: secretary:fgos-3e7b@fg-server2
---

# Why

The bench projects at /var/tmp/r/cli-bench-2 and cli-bench-3 installed real watcher timers into the systemd user manager; the timers ran and failed 166 times because the release they pointed at had been removed. The supervisor stopped both timers on 2026-12-06. Source: lead:SUPERVISOR.

# Done when

a project under a scratch or bench root cannot install a watcher timer into the real systemd user manager, or its timer is removed when its release or project is cleaned up, with one proof.

# Notes

Both timers are already stopped; this row prevents a repeat.

## Closed by

Plan 261208-1813-release-land-no-false-fail, fix commit 6eb2986d1c on branch release-land-no-false-fail (hash may change at land). Cause: the timer plan only compared the state root and never the project location. A project under /tmp, /var/tmp or $TMPDIR (and not under home) now plans no timer; the dead-unit sweep in the timer fix already removed units whose binary or directory is gone.
