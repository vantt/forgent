---
id: p-tovyskbyqb
title: Confined non-blind workers can reach the systemd user manager and session D-Bus (systemd-run…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-24 by the independent review of the cc-socks confinement fix (report: ~/projects/forgent-worktrees/mailbox-evidence/code-review-confinement-cc-socks.md). Non-blind confined workers see the user runtime dir; systemd-run --user via the user manager would run commands unconfined, and the session bus carries the secret service (live on fg-server). Plausible, not exercised against the live sockets. Candidate fix: hide all of {runtimeDir} for confined workers and bind back only each worker's own attempt socket under {runtimeDir}/fgos; needs an owner decision. Lane: runner confinement.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-kqyatnkjdu
old status: todo
kind: bug
deps: none
refs: none
