---
id: p-iouvty55g7
title: The plan-ready-waiting event is raised for a ready plan pinned to another machine, so the supervisor here wakes for nothing
status: proposed
area: supervision
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-op5c@fg-server
---

# Why

core/watcher/definitions/plan-ready-waiting.query.json selects every plan whose latest status is ready and has no host condition. Admission on this machine always holds a plan pinned to another machine (held-other-machine), so the wake can do nothing. Seen twice on fg-server for fast-lane plans pinned to fg-server2-jdp2bv: 2026-12-25, event be3b1c8aba4fe308, plan 261225-1131-fast-p-t3cmgy2yx4; and 2026-12-29T17:54:22Z, event 193dbb7264a55369, plan 261230-0054-fast-p-tnzd2tweod. Each wake is a full supervisor session.

# Done when

A ready plan whose host names another machine raises no plan-ready-waiting wake on this machine. The pinned machine still raises it, and an unpinned ready plan still raises it. A test covers the three cases.

# Notes

Sibling rows for other events: p-glx6qi7n7v (plan-no-progress) and p-ot55kyrcmv (plan-drafted); one fix of the host condition may serve all three. The watcher code was not read, only the query definition. Friction class: wake-for-plan-pinned-to-other-machine.
