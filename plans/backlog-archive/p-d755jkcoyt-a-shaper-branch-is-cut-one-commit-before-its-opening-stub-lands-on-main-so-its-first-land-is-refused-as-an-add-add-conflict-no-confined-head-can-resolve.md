---
id: p-d755jkcoyt
title: A shaper branch is cut one commit before its opening stub lands on main, so its first land is refused as an add/add conflict no confined head can resolve
status: done
statusC: done
area: session-host
workType: task
source:
  - discussion:ds-67wbywrx4h
created: 2026-12-26
createdBy: supervisor:fgos-k2dz@fg-server2
---

# Why

On 2026-12-26 on fg-server2 two shapers (ds-ss7bbd5ati, ds-oeexio66vo) had their first land refused land-conflict-aborted on their own DISCUSSION.md. In the first, the head start cut the branch at c6338ff321 and commit 92561914e8 landed the stub of the same file right after. The shaper cannot write git, no shaper or supervisor door merges the target, so each discussion waited over an hour for an unconfined session.

# Done when

A shaper started for a new discussion lands its first round with no add/add conflict on DISCUSSION.md, for example because its branch starts from the commit that carries the stub. A test owns the order of the two steps.

# Notes

Seen in events b6b7930045a7f6f4 and a44cbfbe2d481df1. The cut point was read for ds-ss7bbd5ati only; for ds-oeexio66vo only the conflict and the stub were read. In both, main held only placeholder text the branch had replaced.
