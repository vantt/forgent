---
id: p-nej3s66fjl
title: Event Store git-child-count tests run on Windows
status: proposed
priority: P3
area: event-store
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

Three Event Store Rust test files (git_children, read_head_children, sync_unchanged_mirror) count the Git child processes a seal, read or sync starts by putting a `git` wrapper script first on PATH. A Windows process search finds git.exe and never a script of that name, so the wrapper sees no call and the counts cannot be observed; they stay on Linux and macOS.

# Done when

The three files count Git children on Windows through a wrapper a Windows process search finds (for example a small git.exe shim built for the test), and their cfg gate admits Windows.

# Notes

Named gap of plan 261220-1626-windows-ci-green phase 2. Files: packages/event-store/rust/tests/git_children.rs, read_head_children.rs, sync_unchanged_mirror.rs. The shared script helper is fgos_process::test_support::install_script (unix only, packages/process).
