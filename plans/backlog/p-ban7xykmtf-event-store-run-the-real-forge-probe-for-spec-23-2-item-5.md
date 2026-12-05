---
id: p-ban7xykmtf
title: "Event store: run the real-forge probe for spec §23.2 item 5"
status: done
priority: P3
area: event-store
created: 2026-12-03
createdBy: lead:fgos-xao4@fg-server2
---

# Why

Item 5 (three clones over a real forge) has evidence only against a local bare remote: three_clones.rs, shared_machine_id.rs and offline_sync.rs. The owner's real-forge probe, scripts/event-store/forge-probe.sh, has never been run, so publication over a hosted forge is still unproven. Found by tier-3 plan 261203-0930 phase 10 while rechecking event-store spec §23.2 on main (docs/platform/event-store/spec.md §23.2 status table).

# Done when

forge-probe.sh has run against the project's real forge, its report is under plans/reports/, and the §23.2 table marks item 5 closed with that report as evidence.

# Notes

This needs the owner's forge credentials, so the owner or a supervisor host step runs it, not a sandboxed worker.

2026-12-04, plan 261203-1922: owner item, forge-probe.sh needs the owner's forge credentials; handed to the secretary by plan 261203-1922.

Owner order 2026-12-04 12:2x: the supervisor runs forge-probe.sh on the host with his forge credentials; report goes under plans/reports/.

Done 2026-12-05 (owner order 2026-12-05 16:39, backlog cleanup): the real-forge probe ran 2026-12-04 and passed, see plans/reports/supervisor-261204-1227-event-store-real-forge-probe.md. The event-store spec §23.2 table row 5 still says open and needs its own edit.
