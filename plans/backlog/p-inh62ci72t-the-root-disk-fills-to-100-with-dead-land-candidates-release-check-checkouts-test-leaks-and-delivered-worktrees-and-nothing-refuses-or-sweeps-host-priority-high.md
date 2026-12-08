---
id: p-inh62ci72t
title: The root disk fills to 100% with dead land candidates, release-check checkouts, test leaks and delivered worktrees, and nothing refuses or sweeps (host, priority high)
status: proposed
priority: P1
area: host-runtime
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
planner: head:planner-p-inh62ci72t
host: fg-server2-jdp2bv
---

# Why

/ hit 100% twice on 12-07/08: it killed a land (c-13588), a lead's request door (timeouts from 18:57Z) and the supervisor's first land (No space left on device). Found: 23 dead land candidates from 11-27 in .fgos/runtime/git-candidates (19G), stale release-check checkouts, /tmp/mbx-confined-* leaks (8G), about 139G of delivered worktrees never removed, 160 staged releases (11G).

# Done when

Land and gate refuse to start below a free-space floor and say so by name; one periodic sweep removes dead candidates, check checkouts and leaks through the existing doors; delivered worktrees are removed at plan close.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
