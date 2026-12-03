---
id: p-3cqqsdefmb
title: Mapped spawn through Command can lose the exec-error pipe when a mapped slot is held by another thread's descriptor
status: proposed
priority: P2
area: process
created: 2026-12-03
createdBy: lead:fgos-vjvo@fg-server2
---

# Why

Release check c-3960-1796299729474 (tip f81fd9d509, 2026-12-03, load up to 89) failed packages/process/rust/src/mapped.rs:1138 with_command_closes_leaks_and_gaps_without_a_close_loop_and_reports_exec_errors: spawning a missing program returned Ok instead of NotFound. The same code was green in run c-6331-1796296760017. Suspected cause, unproven: with_command places a close-on-exec placeholder only on mapped slots that are free when it checks (fcntl F_GETFD); a slot then open in another thread (parallel tests, or a multithreaded host) that closes before Command::spawn lets Command's exec-error pipe take that number, and the pre_exec dup2 overwrites it, so an exec failure is reported as a running child.

# Done when

with_command reserves every mapped slot for the whole spawn regardless of who held it at check time (or detects the pipe on a slot), and a test that closes a slot-holding descriptor from another thread between check and spawn still gets NotFound for a missing program.

# Notes

Found while gating plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 14; the test and with_command come from 597e0e28f8, outside that plan's changes.
