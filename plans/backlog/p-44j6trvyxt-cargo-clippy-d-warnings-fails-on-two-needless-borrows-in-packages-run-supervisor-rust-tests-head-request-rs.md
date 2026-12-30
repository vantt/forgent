---
id: p-44j6trvyxt
title: cargo clippy -D warnings fails on two needless borrows in packages/run-supervisor/rust/tests/head_request.rs
status: proposed
area: run-supervisor
workType: bug
created: 2026-12-30
createdBy: agent:claude-nq7s@fg-server2
---

# Why

On main at 2026-12-30, cargo clippy --workspace --all-targets --keep-going -- -D warnings reports two errors, at lines 4086 and 4325 of packages/run-supervisor/rust/tests/head_request.rs. The pre-land verify does not run clippy, so it reaches main unseen.

# Done when

The same clippy command exits 0 on main.

# Notes

Seen by lead:FLEET while checking fleet-coordination/plan, which does not touch that file.
