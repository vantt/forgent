---
id: p-rbey23p7n3
title: Atomic file writes leave their temporary files behind when the process dies, and nothing removes them
status: proposed
area: durable-file
workType: task
created: 2026-12-26
createdBy: shaper:fgos-tlie@fg-server2
---

# Why

On fg-server2 on 2026-12-26 the machine state root (~/.local/state/fgos) held 90 files named .durable-file-<pid>-<n>.tmp at its top level, 73 of them empty, the oldest seen from 2026-12-14, and .git/fgos/events of the main checkout held 77 more. They are never read and only add up.

# Done when

A temporary file of a durable write whose writer is dead is removed by a run that happens by itself, never one of a live writer; a test kills a writer between create and rename and shows the file gone after that run. The two folders above hold no such file from a dead writer.

# Notes

Found while shaping ds-oeexio66vo. That design moves the event store's own files into SQLite, which ends the leftovers there but not in the state root or for other users of durable-file. Not proven: that a killed writer is the cause; the names carry a pid. Who removes them (durable-file on its next write, or the keeper) is open.
