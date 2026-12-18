---
id: p-udfc3pk6f2
title: "macOS: give the Event Store a native file identity on macOS"
status: done
statusC: done
priority: P2
area: event-store
workType: task
ceiling: plan
created: 2026-12-17
createdBy: agent:claude-x2in@fg-server2
---

# Why

On macOS the Event Store answers event-store-unsupported-platform: store identity requires a native file identity. About 12 of the 147 macOS npm test failures (status, sync, JSONL export, ownOrigin, raw append, knowledge claims).

# Done when

The Event Store identity works on macOS (device and inode based, as on Linux) and the Event Store tests pass on a macOS CI runner.

# Notes

Found by the macOS scoping read of run 49996400556 on 2026-12-17. Independent of the Git WAL port; needs the event-store crate read first.
