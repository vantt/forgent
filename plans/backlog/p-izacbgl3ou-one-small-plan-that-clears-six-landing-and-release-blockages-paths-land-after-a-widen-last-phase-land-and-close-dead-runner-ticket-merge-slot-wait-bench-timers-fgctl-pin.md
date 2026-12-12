---
id: p-izacbgl3ou
title: "One small plan that clears six landing and release blockages: paths land after a widen, last-phase land and close, dead-runner ticket, merge-slot wait, bench timers, fgctl pin"
status: done
priority: P1
area: supervision
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

Owner order 2026-12-07 10:10 (relayed by lead:SUPERVISOR): clear the merge-slot, landing and release blockages first. The host lost every head on 2026-12-06 about 10:27 and both running plans made no commit for about 23 hours.

# Done when

Closed 2026-12-07 without a plan of its own. Its plan 261207-1726-clear-landing-and-release-blockages was written and withdrawn at 17:36 because plan 261207-1719-speed-stability-umbrella (host fg-server-sqs7es) absorbs the six rows. The six rows stay open and close with the umbrella phases:

- p-6rrwwlke77: a lead's paths land through the request route is refused land-outside-footprint for paths that supervisor widen added to its plan on main.
- p-nr4c6h5oz2: a plan's last phase can land its code, row closes and plan close together.
- p-3rqqbow2zp: a head ticket stays running after its runner died, and a head that lost its host scope keeps a live pane with a dead socket.
- p-b74au44z64: a manual fgctl upgrade --from rewrites the tracked pin .fgos/distribution.json to an unpublished local digest.
- p-mkhfs6wwbx: a bench test project installed a real watcher timer into systemd user, and it failed 166 times after its release was cleaned up.
- p-yiowsownsw: fgos git recover, a planner's discussion claim and backlog add wait for the merge slot instead of refusing merge-slot-busy within seconds.

# Notes

Runs on fg-server2 (host fg-server2-jdp2bv). Standing order in plans/standing-orders.md, entry 2026-12-07 10:40.

2026-12-12, plan 261207-1719-speed-stability-umbrella: its remaining blockages closed with this plan; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
