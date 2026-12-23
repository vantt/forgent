---
id: p-bmani6wx6l
title: Sandbox probe test each_basic_probe_passes_on_a_sound_sandbox_and_fails_on_its_red_falsifier fails when the file descriptor is already 9
status: proposed
area: execution
workType: task
goal: p-nv73qllhlz
created: 2026-12-23
createdBy: secretary:fgos-b64q@fg-server
---

# Why

run_with_fd9 (packages/execution/engine/src/confinement/cleanup/probes/sandbox.rs:69) calls dup2(fd, 9). When fd is already 9 the call does nothing, close-on-exec stays set and the child has no descriptor 9. The lead reports reproducing it outside the test; the supervisor read the code and agrees. Trunk red.

# Done when

Close-on-exec is cleared when fd is already 9, and a test covers that case on every run.

# Notes

Seen once in release check c-274540-1798024584335 (event f1f76e9e99a8315a), lead of plan 261222-1321. Owner: head:supervisor-forgent.
