---
id: p-oly34yhexh
title: Message bus test worlds left by killed or failed runs pile up in /tmp, 15 GiB on one machine
status: done
statusC: done
area: message-bus
workType: bug
goal: p-o63guh5vrp
created: 2026-12-29
createdBy: agent:claude-gmzk@fg-server2
---

# Why

On 2026-12-29 fg-server2 had /tmp (tmpfs, 19 of 23 GB used) mostly filled by mb-* directories made by apps/fgos/tests/message_bus_world, about 0.4 to 1.2 GB each. World::drop removes the directory only when the test process gets there without panicking: a panic keeps it on purpose for inspection, and a killed process never runs drop. Nothing removes an old one later.

# Done when

After a message bus test run that is killed or fails, its world directory is removed by one mechanism without a person, after at most a stated time kept for inspection; a world of a live test process is never removed; the owning test proves it.

# Notes

Removed by hand on 2026-12-29. Narrower case of p-27whxsqinh (test temp directories in /tmp); p-54ilseqmjr records the same measurement for the quota side. fgos_process::test_support::temp_dir already registers removal at exit and is the first thing to reuse, though it also does not cover a killed process.
