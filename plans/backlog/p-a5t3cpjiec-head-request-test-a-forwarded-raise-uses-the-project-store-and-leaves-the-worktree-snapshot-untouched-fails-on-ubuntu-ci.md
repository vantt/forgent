---
id: p-a5t3cpjiec
title: head_request test a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched fails on ubuntu CI
status: done
priority: P2
area: run-supervisor
created: 2026-12-04
createdBy: lead:fgos-o3ok@fg-server2
---

# Why

process-containment run 47191507438 (main 23d0475f22, 2026-12-04), containment ubuntu-latest, step Test containment drivers: the test panics at packages/run-supervisor/rust/tests/head_request.rs:2846.

# Done when

The test passes on ubuntu-latest in process-containment, or its cause is named and fixed; a local pass is not enough.

# Notes

Found by plan 261203-1922 criterion 4 (debt-ok). Not one of that plan's tests; tier 4 (261203-1159) owns head_request.rs work.

Done by plan 261204-1134-tiers-0-8-late-rows phase 5, landed at 8b1e014c87 (2026-12-04). The cause was the missing host binary, so `process-containment.yml` gained a "Build the host binary" step (`cargo build --locked -p fgos --bin fgos`) immediately before "Test containment drivers" on all three matrix OSes. Proof `cargo test -p fgos-run-supervisor --test head_request`: 98 passed once that build ran; the ubuntu containment job's own run is the wait the phase report names.
