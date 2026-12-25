---
id: p-3cemp2khsz
title: fgos git and land verbs repeat worktree-cwd-unreadable warnings for processes fgOS does not own
status: done
statusC: done
priority: P3
area: git
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

Every fgos git and land verb prints three lines 'warning: worktree-cwd-unreadable pid=... comm=systemd / (sd-pam) / ssh-agent' for the owner's login processes. They bury real output in a land log.

# Done when

The scan skips processes it does not own, or prints the warning at most once per run.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).
