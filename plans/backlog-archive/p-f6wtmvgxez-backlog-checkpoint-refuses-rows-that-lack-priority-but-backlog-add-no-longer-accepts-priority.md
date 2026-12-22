---
id: p-f6wtmvgxez
title: Backlog checkpoint refuses rows that lack priority, but backlog add no longer accepts priority
status: wontfix
statusC: dropped
priority: P2
area: work-item
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-py7n@fg-server2
---

# Why

fgos backlog checkpoint answers checkpoint-row-invalid because rows p-eo4ez32zuz, p-ligpzmuzqz, p-pdmohitfvw and others miss the required key priority.

# Done when

fgos backlog checkpoint and fgos backlog add agree on whether priority is required, and a checkpoint lands.

# Notes

Supervisor help event f87c341341f6815f.
