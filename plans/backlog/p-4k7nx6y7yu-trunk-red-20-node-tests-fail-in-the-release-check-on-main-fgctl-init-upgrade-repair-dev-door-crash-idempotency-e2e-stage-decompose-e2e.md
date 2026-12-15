---
id: p-4k7nx6y7yu
title: "Trunk red: 20 Node tests fail in the release check on main (fgctl init/upgrade/repair, dev door, crash-idempotency e2e, stage-decompose e2e)"
status: proposed
priority: P1
area: unplaced
workType: task
created: 2026-12-15
createdBy: secretary:fgos-qbbo@fg-server2
---

# Why

Release ticket c-38393-1797298643155 ended checks-failed, so the supervisor stopped releasing (help event f0169164d80e0e47). The failures sit in fgctl init, upgrade and repair tests, the dev-door test, e2e crash-idempotency and e2e stage-decompose.

# Done when

The release check on main passes these tests, or each failure is shown to also fail at an earlier commit and is owned by its own row.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-38393-1797298643155.log. Possibly related to the frozen land door (p-w5meuxhkgy) and git-driver-io (p-gh6ihriifc); a shared cause is not yet proven. Related existing rows: p-5ltd7wkj7v (second fgctl init exits 2), p-asil2r35e4.
