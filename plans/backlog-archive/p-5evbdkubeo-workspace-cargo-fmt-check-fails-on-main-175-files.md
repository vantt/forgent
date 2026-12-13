---
id: p-5evbdkubeo
title: Workspace cargo fmt check fails on main (175 files)
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

cargo fmt --all -- --check exits 1 on main: 175 Rust files outside packages/mailbox are unformatted (run-supervisor 42, process 28, git 27, holder-lock 22, others). Found 2026-10-21 by the mailbox V1 lane, which scoped its own gate to its crate. Fix lane by lane or once with a formatting commit; consider a CI/pre-commit fmt gate so it does not drift again. Separately: workspace Cargo.toml lists packages/durable-file/rust twice (lines 7 and 24).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-hls
old status: todo
kind: chore
deps: none
refs: none
