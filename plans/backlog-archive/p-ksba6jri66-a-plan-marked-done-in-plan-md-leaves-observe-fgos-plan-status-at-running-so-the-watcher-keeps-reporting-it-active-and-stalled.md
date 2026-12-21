---
id: p-ksba6jri66
title: A plan marked done in plan.md leaves Observe fgos.plan.status at running, so the watcher keeps reporting it active and stalled
status: done
statusC: done
priority: P2
area: observe
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-10
createdBy: supervisor:fgos-d6e3@fg-server2
---

# Why

Plan 261208-1813-release-land-no-false-fail is done in plan.md and its lead retired on 2026-12-09, but the newest Observe fgos.plan.status record is still running (2026-12-08). watcher-active and plan-no-progress read the projection, so they raise false stall events for a closed plan. Found by the independent periodic review on 2026-12-10.

# Done when

Closing a plan as done writes the done record to Observe through the same door, and a test shows a done plan raises no plan-no-progress event.

# Notes

Supervision queue event c3000a8c2610cfc8 (2026-12-10).
