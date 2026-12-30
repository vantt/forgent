---
id: p-vuki5lfk5o
title: Time a two-file paths land on fg-server before and after the ignored-file read stops walking the store
status: proposed
area: git
workType: task
discoveredFrom: p-7d3bxwnsxr
notBefore: 2027-01-02T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-26
createdBy: lead:fgos-w2ar@fg-server2
---

# Why

254331f245 makes a commit limited to named paths read ignored files only under those paths. The plan 261226-0903-fast-p-7d3bxwnsxr was asked for the timing of a whole `fgos land --paths` of two files on fg-server before and after, with the load noted. Its lead ran on fg-server2 and could not take it.

# Done when

On fg-server, `fgos land --paths` of two changed files is timed on a release without 254331f245 and on one with it, each with its commit step time and `uptime`; the commit step of the second stays well inside the 120 s git timeout. Owner: supervisor.

# Notes

Take the first number before fg-server activates a release holding 254331f245; after that it can only come from an older release. The land's answer carries its step times. Known before the fix on fg-server: two lands ended git-timeout at step commit after 472 s and 519 s at load about 104; the ignored listing alone took 18.1 s at load 6. On fg-server2 the read visited about 153,700 directories in 1.2 to 3.3 s with the exclusion, 4 directories in about 5 ms without it.
2026-12-30 09:05 +07, head:supervisor-forgent on fg-server2: not measured, it can only be taken on fg-server. Asked of claude-k232@fg-server, lead of plan 261229-2303 (mail cd966a43cfc77ef9): keep the step times, uptime and release of its next two-file paths land.
