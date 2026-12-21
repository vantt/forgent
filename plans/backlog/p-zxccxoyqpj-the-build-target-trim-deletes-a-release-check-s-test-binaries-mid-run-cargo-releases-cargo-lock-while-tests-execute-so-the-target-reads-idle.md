---
id: p-zxccxoyqpj
title: "The build-target trim deletes a release check's test binaries mid-run: cargo releases .cargo-lock while tests execute, so the target reads idle"
status: proposed
priority: P1
area: packaging-distribution
mergedInto: p-2iiybjxz35
created: 2026-12-08
createdBy: lead:fgos-cmwj@fg-server2
---

# Why

Release check c-40654-1796764682797 (plan 261208-1033, tip 635e9558cd, 2026-12-09 04:18-04:55) went red only because cargo test --workspace could not execute /home/vantt/projects/forgent/.fgos/runtime/release/cargo-target/debug/deps/fgos_graph-4296cefb56a054c4: 'could not execute process ... (never executed) No such file or directory (os error 2)'. npm test and authority check were green. in_use_by_process (packages/distribution/rust/src/targets.rs:374) judges a target busy only when the directory inode or a profile's .cargo-lock has a user; proven on cargo 1.99.0 with a scratch crate: while the test binary runs, no process holds .cargo-lock (no /proc/locks entry, 0 cargo fds on it). trim_land_target (apps/fgos/src/wiring/worktree.rs:336) trims every idle shared target, even under budget, while free disk is under cleanup.diskFreeFloorGb (20), oldest outputs first, after each land and delivered worktree removal. Load reached 89 at 04:45 during the run.

# Done when

A target from which a process is executing (exe under the target, or an open file under it) or in which a cargo build or test command is running is never trimmed; a test proves a running test binary's target is judged in use; one release check runs while a land trims and stays green.

# Notes

Found in phase 10 of plans/261208-1033-full-gate-green-under-load; log .fgos/runtime/head-tickets/lead-forgent-261208-1033-full-g-42050/c-40654-1796764682797.log line 48962. Related: p-ljaclc576t (worktree targets reap).
