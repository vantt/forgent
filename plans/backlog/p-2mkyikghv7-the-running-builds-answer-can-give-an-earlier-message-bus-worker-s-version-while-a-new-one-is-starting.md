---
id: p-2mkyikghv7
title: The running-builds answer can give an earlier message-bus worker's version while a new one is starting
status: proposed
area: message-bus
workType: bug
created: 2026-12-30
createdBy: agent:claude-nq7s@fg-server2
---

# Why

message-bus status.json carries a version and no process identity or digest. When the new bus holds its lock and has not yet written status, fleet query distribution.running-builds reads the previous worker's version and says running. Found by the review of the fleet-coordination plan's first query (2026-12-30).

# Done when

The bus status names the process and build that wrote it, and the query uses it only while that process is alive, proven by a test with a stale status and a held lock.

# Notes

apps/fgos/src/wiring/fleet/builds.rs message_bus(); packages/message-bus/rust/program writes status.json.
