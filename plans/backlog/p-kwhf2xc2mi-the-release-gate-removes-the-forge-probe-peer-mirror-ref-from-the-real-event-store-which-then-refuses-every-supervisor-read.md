---
id: p-kwhf2xc2mi
title: The release gate removes the forge-probe peer mirror ref from the real event store, which then refuses every supervisor read
status: proposed
priority: P1
area: event-store
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-10
createdBy: agent:claude-jpko@fg-server2
---

# Why

On 2026-12-10 the ref refs/fgos/remotes/origin/events/forge-probe-mx8jitib vanished twice while a release gate ran. fgos supervisor raise, wake and queue then answered store-unavailable (event-store-mirror-rewound), the supervisor head sat stuck for about 40 minutes, and one release failed at authority check --record (the event store kept moving). Restoring the ref at its old commit cleared it each time. The cause was not proven: the event-store tests in the gate are the suspects.

# Done when

A release gate leaves refs/fgos in the real clone exactly as it found them (a test proves it), and a vanished peer mirror kept only in a cached history checkpoint is skipped with a warning instead of refusing the supervisor queue read.

# Notes

Evidence: packages/supervision/rust/src/queue.rs raises unavailable on any skipped mirror; packages/event-store/rust/src/read.rs keeps the baseline for a vanished peer. Workaround used: git update-ref of the ref to 1cddb01f70a4e12e1b81d369dbc0edfca36012ad.
