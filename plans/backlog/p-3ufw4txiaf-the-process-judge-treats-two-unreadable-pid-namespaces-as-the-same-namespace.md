---
id: p-3ufw4txiaf
title: The process judge treats two unreadable pid namespaces as the same namespace
status: proposed
priority: P2
area: process
created: 2026-12-01
createdBy: lead:fgos-gjzi@fg-server2
---

# Why

fgos_process::facts records pid_ns id "unknown" when Linux refuses the namespace read, and judge compares pid_ns as strings (packages/process/rust/src/facts.rs about 221-228). A writer and an observer that both failed the read compare equal, so a pid absent in the observer's namespace can read as Dead. Since plan 261201-1203 a Dead verdict settles another writer's git chain, so a false Dead now removes live work, not only a stale record.

# Done when

judge answers Unknown whenever either side's pid namespace is unknown, with a test in the process crate's owning proof; no caller compares namespace strings itself.

# Notes

Found by the phase 1 review of plans/261201-1203-git-settles-a-dead-writers-operation-itself; outside that plan's footprint.
