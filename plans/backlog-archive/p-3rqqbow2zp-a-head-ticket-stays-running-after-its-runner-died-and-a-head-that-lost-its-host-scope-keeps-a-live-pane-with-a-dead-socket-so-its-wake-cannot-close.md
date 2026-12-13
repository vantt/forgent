---
id: p-3rqqbow2zp
title: A head ticket stays running after its runner died, and a head that lost its host scope keeps a live pane with a dead socket so its wake cannot close
status: done
priority: P1
area: runner
created: 2026-12-06
createdBy: secretary:fgos-3e7b@fg-server2
---

# Why

Ticket c-80027 stayed running after its runner was dead and had to be fixed by hand; a head lost its host scope while its pane stayed alive, so the request socket was dead and the wake could not close. Evidence: plans/reports/supervisor-261206-0722-wake-socket-lost.md. Source: lead:SUPERVISOR, 2026-12-06.

# Done when

a ticket whose runner is dead settles to a terminal state by itself, and a wake whose head lost its socket or host scope is closed or replaced by the host without a manual fix, with one proof for each.

# Notes

Both cases block a wake from closing and cost manual repair.

Second cause, 2026-12-07: release-check ticket c-3966-1796621538824 of plan 261205-1653-stabilize-unit-runs-release-and-heads stayed `running` after its gate died on ENOSPC at 13:06 (the ticket write under a full disk was lost); the lead polled it for 1.5 hours. Done when must also cover a ticket whose unit is gone and an ENOSPC on the ticket write (raised as coordination-help 2e11bcada5e457c0).

2026-12-12, plan 261207-1719-speed-stability-umbrella: 7e61bb164a (ENOSPC-lost ticket write settles), 88c70e6919 and dd298924cc (a wake whose head lost its socket is closed or replaced); landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
