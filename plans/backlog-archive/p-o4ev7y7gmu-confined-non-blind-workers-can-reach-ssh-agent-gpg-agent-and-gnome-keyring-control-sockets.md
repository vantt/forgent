---
id: p-o4ev7y7gmu
title: Confined non-blind workers can reach ssh-agent, gpg-agent and gnome-keyring control sockets
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-24 by the same review: credential-agent sockets in the user runtime dir are reachable by non-blind confined workers, so a worker could sign with the owner's keys. Plausible, not exercised. Same candidate fix as the systemd/bus item (hide {runtimeDir}, bind back own attempt socket). Also: {runtimeDir}/fgos is bound writable into every terminal launch, so a worker reaches every attempt's control socket, not only its own; and pipewire/pulse/X11 sockets are reachable. Lane: runner confinement.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-q5uu5odeta
old status: todo
kind: bug
deps: none
refs: none
