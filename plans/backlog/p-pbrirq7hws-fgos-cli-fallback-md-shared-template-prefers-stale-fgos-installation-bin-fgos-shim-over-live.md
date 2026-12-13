---
id: p-pbrirq7hws
title: fgos-cli-fallback.md shared template prefers stale .fgos/installation/bin/fgos shim over live…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-cli-fallback.md shared template prefers stale .fgos/installation/bin/fgos shim over live bin/fgos.mjs in dev checkout, causing wrong verdicts. Confirmed: running cleanup tsk-hem via the staged shim returned 'not ready, TTL 5d not elapsed' (stale message text 'since entering cleanup' not found anywhere in current source), while node bin/fgos.mjs cleanup tsk-hem (same id, same moment) correctly returned to:done. The shared fallback (plugins/fgOS/skills/_shared/fgos-cli-fallback.md) checks FGOS_INSTALL_BIN before FGOS_BIN, so every plugin-skill CLI call in this dev checkout risks running stale staged logic instead of the current repo. Fix: in a dev checkout (bin/fgos.mjs present and this is the forgent repo itself), prefer bin/fgos.mjs over the installation shim, or detect/warn on staleness (e.g. compare shim's embedded version/hash against repo HEAD).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-j33
old status: todo
kind: bug
deps: none
refs: none
