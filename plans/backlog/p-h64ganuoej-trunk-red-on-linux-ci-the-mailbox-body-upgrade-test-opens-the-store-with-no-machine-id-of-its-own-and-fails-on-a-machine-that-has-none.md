---
id: p-h64ganuoej
title: "Trunk red on Linux CI: the mailbox_body upgrade test opens the store with no machine id of its own and fails on a machine that has none"
status: proposed
area: mailbox
workType: bug
created: 2026-12-27
createdBy: supervisor:fgos-iauz@fg-server
---

# Why

CI job `cargo (workspace)` failed on main in two runs in a row, 52053688727 (239cef8739, the Store land of points 4 and 5) and 52060772802 (4bfc8c1587), each with this one test: `wiring::mailbox_body::tests::a_body_is_published_over_an_earlier_record_and_not_behind_a_held_event_seal` in apps/fgos/src/wiring/mailbox_body.rs:1056. It panics with `store-open-failed: Machine(StoreMachineId, machine id missing: No such file or directory)`. The likely cause, not proven by a local run: the test calls `store_host::clone_at` without preparing a machine id, so it passes only on a machine that already has one. Cargo stops at the first failing target, so the targets after it did not run in either job, and other failures may be hidden behind it. The Store release checklist (plans/261226-1756-store-fast-front/release-rehearsal.md) wants main green before the first release that carries the Store.

# Done when

The test prepares its own machine id and passes with an empty HOME and state root, and the CI job `cargo (workspace)` runs every target and is green on main, or each further failure it uncovers has its own row.

# Notes

Found by the supervisor wake of 2026-12-27 17:01 +07 on fg-server. No commit has touched mailbox_body.rs since the second red run. Windows and macOS jobs are red in the same runs too; they were not examined here.
