---
id: p-nke5kdz2df
title: Six Rust test binaries stay apart only because they call set_var; move their env reads behind a parameter
status: proposed
priority: P3
area: execution
workType: task
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-2353 phase 3 merged 34 test binaries into 19 in four crates (-45% bytes, -40% CPU-s). Six files stay apart only because they call std::env::set_var: engine settlement, transport_round, unit_run; run-supervisor controller_trust_store, release_slot_step, steps_portable. Each separate binary costs link time and ~150 MB written per rebuild.

# Done when

The production code those tests exercise takes the env values as a parameter (or a port), the six tests stop calling set_var, and they join their crate's tests/all.rs with the test count unchanged.

# Notes

Follow-up of plan:261218-2353-rust-test-run-faster phase 3 (p-rqwepjefce), closing note implement-261219-0852-phase-03-closing.md. Changes production code, so it is its own row.
