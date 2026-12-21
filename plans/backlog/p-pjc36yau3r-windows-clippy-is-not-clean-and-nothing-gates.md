---
id: p-pjc36yau3r
title: Windows clippy is not clean and nothing gates it (CI, priority low)
status: proposed
priority: P3
area: process
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-11-21
---

# Why

`cargo clippy -D warnings` for `x86_64-pc-windows-msvc` fails in `packages/process/rust/src/windows_job.rs` and `windows_spawn.rs`, and the msvc check warns `unused_mut` at `packages/distribution/rust/src/fetch.rs:316`. CI runs Windows tests but not Windows clippy, so new warnings land unseen.

# Done when

Windows clippy is clean on the touched crates and a CI job gates it, or the decision not to gate it is recorded.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Supervisor, 2026-12-03: plan 261202-0538 closed without this row. Windows clippy is still not clean and CI cannot reach that step, because cargo cannot clone the private `pkm-core` dependency (plan closing report, criterion 3 debt). Its plan-done commit 4eb40e3022 had set it `done` by mistake; it stays open.
