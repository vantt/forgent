---
id: p-3ufw4txiaf
title: The process judge treats two unreadable pid namespaces as the same namespace
status: done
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

Done by plan 261204-1134-tiers-0-8-late-rows phase 1, landed at 89d663a5d6 (2026-12-04). `judge` and `out_of_scope` now share `same_pid_ns`, which is false for two unreadable namespaces, so two unknown pid namespaces take the other-namespace branch (`Unknown`, or `IdentityUnknown` there) instead of comparing equal, and a new contract vector `both-pidns-unreadable` pins it. Proof `every_vector_judges_as_the_table_says`.
