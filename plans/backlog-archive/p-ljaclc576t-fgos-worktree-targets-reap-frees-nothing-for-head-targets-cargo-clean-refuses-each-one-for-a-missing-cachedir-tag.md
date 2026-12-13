---
id: p-ljaclc576t
title: "fgos worktree targets --reap frees nothing for head targets: cargo clean refuses each one for a missing CACHEDIR.TAG"
status: done
priority: P1
area: host-runtime
created: 2026-12-08
createdBy: supervisor:fgos-2ywc@fg-server2
---

# Why

On 2026-12-08 at 99% disk the supervisor ran `fgos worktree targets --reap`; all seven <worktrees>/targets/head-* dirs (18G, laneOpen false, inUse false) failed with 'missing or invalid CACHEDIR.TAG', so the one sweep door for head cargo targets reclaims nothing and the only other route is a forbidden hand delete.

# Done when

A reap of a closed, unused head target removes it through the door, and a head target created from now on carries the marker cargo clean needs. A head target whose head role has a live holder reports laneOpen true and survives --reap.

# Notes

Evidence: supervisor wake 2026-12-08 ~18:00 +07, help event 84401809aa3d7202. Related: p-inh62ci72t (disk sweep group).

Second gap, seen at 2026-12-08 23:23 +07 (help event 5378f926ad6f7e62): `fgos worktree targets` reported laneOpen false for every head target, including those of four live leads, the secretary and the supervisor, because no registered worktree carries a head lane. Once the reap works, it would wipe live cargo caches on a loaded host. Fixed by the head-reap phase of plan 261209-0854-land-and-disk-reliability, landed with 77b795ecb5: a head cargo directory is created with CACHEDIR.TAG and worktree targets --reap removes the directory of a head no process uses once nothing in it was built within cleanup.ttlDays.
