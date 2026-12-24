---
id: p-vetmecol6r
title: The last-publish mark of machine presence is per project, so a machine that serves two projects shows alive in both
status: done
statusC: done
area: identity
workType: task
ceiling: execute
created: 2026-12-22
createdBy: shaper:fgos-yt2s@fg-server
---

# Why

heartbeat_if_due (apps/fgos/src/wiring/presence.rs) remembers its last publish in one file of the machine state root, identity/presence-published, while the presence ref lives on each project's own origin. When two projects on one machine both run the presence job, the first to publish makes the other answer 'not due' for T/6 seconds (300 by default), so one project's ref can go without heartbeats and that machine may be judged stale there and lose its claims. Read in the code on 2026-12-22, not reproduced; only one project had a scheduler timer on fg-server that day, so no harm was seen.

# Done when

The due check is kept per project (or per presence ref), and one owning test publishes for two clones with different origins under one state root and finds both refs moved within the same interval.

# Notes

Found while shaping ds-wp7ibx6xtx-free-lead-slots-trusted-capacity; out of that discussion's scope. The interval itself is unchanged.
