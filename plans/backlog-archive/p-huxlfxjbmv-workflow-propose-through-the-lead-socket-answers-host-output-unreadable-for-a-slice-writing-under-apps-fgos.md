---
id: p-huxlfxjbmv
title: workflow propose through the lead socket answers host-output-unreadable for a slice writing under apps/fgos/
status: done
statusC: done
priority: P2
area: workflow
workType: task
parent: p-7qit2fi37z
created: 2026-12-20
createdBy: supervisor:fgos-sj76@fg-server2
---

# Why

A confined lead cannot propose slices that touch apps/fgos/ files; fast plan 261220-1745-fast-p-ttkcd62qbb parked phase 1 on it (help event 4b64346829232b04, owner question q-psdeoiutkh). A docs-only slice answers ok, so the fault is in the relay of the host output, not in the slices.

# Done when

fgos workflow propose --slices <file> run by a confined lead through its socket answers the same proposal as an unconfined run for a slice writing under apps/fgos/, with a test owning that behaviour.

# Notes

Seen 2026-12-20 on fg-server. Reported by the lead of plan 261220-1745-fast-p-ttkcd62qbb.
