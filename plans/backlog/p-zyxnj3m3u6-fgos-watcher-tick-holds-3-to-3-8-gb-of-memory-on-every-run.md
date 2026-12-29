---
id: p-zyxnj3m3u6
title: fgos watcher tick holds 3 to 3.8 GB of memory on every run
status: todo
statusC: in-flight
area: runner
workType: bug
created: 2026-12-28
createdBy: agent:claude-onxd@fg-server2
---

# Why

The recorder for p-gpvhdblttq logged fgos watcher tick above 3 GB 33 times between 2026-12-28 14:05 and 14:58 on fg-server2, peak 3.8 GB, one process per run. It runs periodically beside keeper, pulse and agents on a 48 GB host; keeper run, scheduler pulse and presence heartbeat also start at about 0.6 GB, and supervisor plans peaks at 0.6 GB.

# Done when

A watcher tick on this repository stays under 500 MB, and the cause of the growth is named.

# Notes

Log: ~/.local/state/fgos-bigmem-watch/watcher-tick-3gb.log on fg-server2. Not the 40 GB process, which was the unbounded events export.
