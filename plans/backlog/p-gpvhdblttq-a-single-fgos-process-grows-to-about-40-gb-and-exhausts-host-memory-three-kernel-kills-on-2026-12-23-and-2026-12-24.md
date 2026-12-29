---
id: p-gpvhdblttq
title: A single fgos process grows to about 40 GB and exhausts host memory (three kernel kills on 2026-12-23 and 2026-12-24)
status: proposed
area: unplaced
workType: task
notBefore: 2027-01-04T09:00:00+07:00
waitingOn: owner:secretary
created: 2026-12-24
createdBy: shaper:fgos-jdq5@fg-server2
---

# Why

On fg-server2 the kernel out-of-memory killer ended one process named fgos three times: 2026-12-23 22:23:43 (pid 1457116, 42.4 million kB resident), 2026-12-23 22:25:04 (pid 1528615, 42.7 million kB) and 2026-12-24 07:30:44 (pid 144191, 40.5 million kB), local time +07. The host has 48 GB of RAM; at the third kill swap was full too. All three were in session-3.scope, outside any gate scope. A process that takes nearly all of the RAM stalls everything else on the machine, and more RAM would probably only delay it.

Six more kills followed (journalctl -k, anon-rss): 2026-12-24 23:13:45 (pid 2367690, 34.4 million kB), 2026-12-25 13:45:32 (398058, 37.7), 2026-12-26 14:21:25 (1958555, 35.5), 2026-12-26 19:13:04 (2704249, 38.3), 2026-12-27 04:57:44 (3189610, 38.7, swap full, session-3.scope) and 2026-12-27 05:10:28 (3556786, 39.0): nine in all. The thread that triggered the 04:57:44 kill was named `bus_child`; that names the allocator that ran out, not the process that grew.

# Done when

The verb or test that grows is named with a reproduction, its memory use is bounded by a fix at the cause, and a test at the lowest layer that can observe it holds the bound; no kernel kill of an fgos process above 4 GB on the host for 7 days after the fix is activated.

# Notes

Evidence: journalctl -k around the three times. Unknown: which command line it was; the kernel log has no arguments and .fgos/observe/records has no file for the three pids. Found while shaping discussion ds-algqs3yb5t (row p-7slvgtud4b, hardware for land gates). Related goal: p-o63guh5vrp.

Since 2026-12-28 a recorder runs on fg-server2 as the user unit `fgos-bigmem-watch` (script and log in `~/.local/state/fgos-bigmem-watch/`): every 5 s it notes command line, parents and cwd of any `fgos` process above 6 GB. It is transient and must be started again after a reboot. Read `bigmem.log` there first, and stop the unit when the cause is known.

Investigation 2026-12-28: agent transcripts show `fgos events export` running without a bound across seven of the nine kill times (two of those calls came back `Killed`). The cause at the other two (2026-12-24 07:30:44, 2026-12-25 13:45:32) was not found. Since `e801d8343c` (2026-12-27 12:05) the verb refuses a call with no `--stream` or `--since`, and no kill has been logged after it. On the release active on 2026-12-28 an export from an empty `--since` cursor, which reads everything, peaked at 480 MB in 5 s. Not proven: why the older reader needed about 40 GB, and that no test holds a memory bound.

