---
id: p-54ilseqmjr
title: A full /tmp quota on a machine stops host-side fgOS git calls, with no warning before and a refusal that hides the cause
status: proposed
area: process
workType: task
created: 2026-12-28
createdBy: supervisor:fgos-juu4@fg-server2
---

# Why

On 2026-12-29 about 01:12 on fg-server2 the per-user quota of the tmpfs /tmp was used up (19 GB of 23 GB used; a 4 MB write failed 'Disk quota exceeded'). In the same minutes host-side fgOS git calls refused git-spawn-failed: supervisor plans, backlog add, the keeper's claim-release and its disk-sweep. Runs of one plan stopped and a reviewer that had delivered its result settled failed. That the full /tmp caused the git refusals is inferred from the timing, not proven. Nobody was told before it was full, and the refusal carries no underlying error.

# Done when

The cause of git-spawn-failed under a used-up /tmp quota is measured. The keeper's disk sweep still runs when /tmp is full. The refusal names the operating system error behind it. The machine reports /tmp use against its quota before it is used up, and what filled /tmp on fg-server2 is named with its owner and freed by the door that made it.

# Notes

Serves goal p-o63guh5vrp. Plan together with p-e2cj4h32jl. Source: supervisor events 4c06f69ec3e63171, e1d1490aa7351e17 and 928f7212457e6969.

Measured 2026-12-29 about 06:50: 14 GB of the 19 GB was 17 leftover `/tmp/mb-*` folders made by `apps/fgos/tests/message_bus_world`, every one from a test process that had died (its `Drop` never ran). Removing them left 5.2 GB used.

Seen again 2026-12-30 22:23:44 (+07), supervisor event 8d21ca4e9b31b9ee: the keeper's catch-up step refused `git-spawn-failed: namespace-unavailable: bwrap ended without reporting a gate pid (user namespaces unavailable?)`. It did not last: the main checkout of fg-server2 moved to the new trunk commit at 22:27:57. The event names no machine, and the use of the host's /tmp was not measured, so a full /tmp is not shown to be the cause this time.
