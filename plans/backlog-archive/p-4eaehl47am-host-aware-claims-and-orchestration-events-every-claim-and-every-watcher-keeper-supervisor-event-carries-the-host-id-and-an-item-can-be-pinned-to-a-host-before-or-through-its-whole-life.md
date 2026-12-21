---
id: p-4eaehl47am
title: "Host-aware claims and orchestration events: every claim and every watcher/keeper/supervisor event carries the host id, and an item can be pinned to a host before or through its whole life"
status: done
statusC: done
priority: P1
area: work-item
workType: task
source:
  - discussion:ds-czb3fvckeo
created: 2026-12-21
createdBy: secretary:fgos-lqfl@fg-server2
---

# Why

Several machines (fg-server, fg-server2) run orchestration over one backlog. Claims and coordination events do not carry the machine, so one machine can take or re-raise work another machine already holds (rows and cases that live only on fg-server block supervisors on fg-server2). The owner wants orchestration to decide by machine and never take work a machine already holds.

# Done when

(1) Every claim and every watcher, keeper and supervisor coordination event records the host id. (2) A work item can be pre-assigned a host before any claim, or pinned to one host for its whole lifecycle; only that host may claim or act on it. (3) Another host may take it only after the holder releases it. (4) Orchestration reads (ready, wake, raise) filter by host so no machine redoes or contends for another machine's item. (5) One owning proof per behaviour, extending the existing claim door; no second claim path.

# Notes

Source: owner via Miu, 2026-12-21. Starts at `fgos backlog claim` (refs/fgos/claims on origin, refusal held-other-machine:<host>), the supervision event queue, watcher and keeper. Needs a shaper discussion: where the pin lives (item fact vs claim ref), how the owner writes it, what happens when the pinned host is dead.
