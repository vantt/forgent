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
2027-01-02 09:10 +07, head:supervisor-forgent on fg-server: partly measured from the recorded land tickets. They hold the time the merge slot was held, which includes the commit step, but no separate commit step time. Two-file lands without 254331f245: 36.4 s at load 22.9 (release 39868cb1), 27.0 s at load 15.6 (6c478baa), 25.5 s at load 8.0 (5cd112fe), 5.8 s at load 1.1 (9643ecc5). With it: 5.3 s at load 2.5 (3230752c, ticket c-13528-1798641120517), the only two-file land. Over all paths lands the medians are close, 6.4 s without (27 lands) and 6.0 s with (27 lands). One one-file land with it still held the slot 171.1 s at load 26.1 (ticket c-30124-1798695782880), and its record does not say which step took the time. Open: a commit step time, and a two-file land with the fix under load.
