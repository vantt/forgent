---
id: p-ljaclc576t
title: "fgos worktree targets --reap frees nothing for head targets: cargo clean refuses each one for a missing CACHEDIR.TAG"
status: proposed
priority: P1
area: host-runtime
created: 2026-12-08
createdBy: supervisor:fgos-2ywc@fg-server2
---

# Why

On 2026-12-08 at 99% disk the supervisor ran `fgos worktree targets --reap`; all seven <worktrees>/targets/head-* dirs (18G, laneOpen false, inUse false) failed with 'missing or invalid CACHEDIR.TAG', so the one sweep door for head cargo targets reclaims nothing and the only other route is a forbidden hand delete.

# Done when

A reap of a closed, unused head target removes it through the door, and a head target created from now on carries the marker cargo clean needs.

# Notes

Evidence: supervisor wake 2026-12-08 ~18:00 +07, help event 84401809aa3d7202. Related: p-inh62ci72t (disk sweep group).
