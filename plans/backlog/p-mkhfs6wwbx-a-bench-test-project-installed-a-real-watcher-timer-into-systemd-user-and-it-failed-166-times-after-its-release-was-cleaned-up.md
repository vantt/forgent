---
id: p-mkhfs6wwbx
title: A bench test project installed a real watcher timer into systemd user, and it failed 166 times after its release was cleaned up
status: proposed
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
