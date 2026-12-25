---
id: p-ev2edbqje2
title: Watcher and keeper passes still do not finish in a few seconds
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

After the first speed-up a watcher tick still takes 10 to 27 s and a keeper run 136 s on a sandbox of real data; wake and snapshot are the slowest keeper steps. Nothing yet calls the single-arrival entry.

# Done when

The row p-n6navlplnv Done-when holds, measured on an activated release.

# Notes

Found while delivering the batch of 2026-12-24.
