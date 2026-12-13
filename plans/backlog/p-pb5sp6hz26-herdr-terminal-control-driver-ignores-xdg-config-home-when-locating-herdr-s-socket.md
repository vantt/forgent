---
id: p-pb5sp6hz26
title: herdr terminal-control driver ignores XDG_CONFIG_HOME when locating herdr's socket
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

herdr 0.9.1 places its socket at XDG_CONFIG_HOME/herdr/herdr.sock when that variable is set (measured for docs/specs/confinement-authority.md 9.3). The Rust herdr terminal-control driver reads only ~/.config/herdr. The confinement mask already covers both.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-o3ge4hkpq3
old status: todo
kind: bug
deps: none
refs: none
