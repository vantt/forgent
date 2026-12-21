---
id: p-nga3o36bfv
title: "Trunk red: event-store kill_append sigkill_at_seven_seal_boundaries fails on main 9035753703"
status: proposed
priority: P1
area: event-store
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-s7da@fg-server2
---

# Why

The lead of plan 261217-2009 reports that cargo test -p fgos-event-store --test all kill_append::sigkill_at_seven_seal_boundaries_recovers_without_loss_or_duplicate fails on main 9035753703 by itself: the child never reaches its checkpoint within the 20 s rendezvous (kill_append.rs:36). The plan did not cause it. The machine was under load average about 30 at the time.

# Done when

The test passes on main under the release check, or its rendezvous is proven to be load-sensitive and fixed so it does not depend on wall-clock speed.

# Notes

Raised as supervision event 2af8cde42c737898 by the lead of plans/261217-2009-macos-event-store-native-file-identity.
