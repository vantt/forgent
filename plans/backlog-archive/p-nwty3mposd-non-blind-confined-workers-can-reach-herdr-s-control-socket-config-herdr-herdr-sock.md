---
id: p-nwty3mposd
title: Non-blind confined workers can reach herdr's control socket (~/.config/herdr/herdr.sock)
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-24 by the confinement fix for tsk-2gsbfe4lqh (branch confinement/hide-claude-sockets): herdr's socket ~/.config/herdr/herdr.sock is hidden only for hostRead:blind dispatches. herdr can type into panes, so a non-blind confined worker reaching it could drive the owner's terminal sessions, comparable to the Claude cc-socks exposure. Needs: confirm whether non-blind workers legitimately need herdr; if not, add it to the machine-private hidden roots with a probe and falsifier. Also review other user-runtime sockets reachable by workers (ssh-agent, gpg-agent, dbus, systemd).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-jhtyx5myh5
old status: todo
kind: bug
deps: none
refs: none
