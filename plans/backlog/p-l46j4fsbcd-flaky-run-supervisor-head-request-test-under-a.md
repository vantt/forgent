---
id: p-l46j4fsbcd
title: "Flaky run-supervisor head-request test under a full suite (run-supervisor, priority medium; source: lead:S6A, 2026-11-19)"
status: done
priority: P2
area: run-supervisor
created: 2026-11-19
---

# Why

`a_ticket_verb_answers_at_once_while_its_detached_runner_outlives_the_route_child` in `packages/run-supervisor/rust/tests/head_request.rs` failed once in a full `cargo test --workspace` run and passed alone and on rerun. A flaky gate test can refuse an unrelated lead's land.

# Done when

The cause is proven (timing bound, shared resource or leaked child) and fixed so the test is deterministic under a loaded full suite; no retry or skip added to make it pass.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Full release gate green at a85112d263 (release check c-93082-1796319197385). Landed in cf0818ae22. Cause proven: the route child's group kill raced the runner's `setsid`, and a 0.3 s delay reproduced it every time. The test now answers only once the runner is in its own session; 20 runs in a row green, no retry.
