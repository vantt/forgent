---
id: p-n6navlplnv
title: A watcher or keeper pass is deterministic work and takes minutes; make each finish in seconds, starting from where the time goes
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

Owner, 2026-12-24, in the ds-tavwapf4xk chat: a deterministic system process with no result after two minutes is bad; make an item to speed up the watcher and the keeper, and look at the event store too. The bus between machines (p-zkqi6v7h45) can carry a change in seconds, but the watcher and keeper then add minutes.

# Done when

The time of a watcher tick and a keeper pass is recorded per step, so the slow step is named by a number. A pass with nothing to do finishes in a few seconds on fg-server2 with its real data and its usual load (the plan sets the figure from the baseline). One arrived item can be handled without re-evaluating everything. A pass does not wait up to 10 s on a contended lock. The number of observe record files a read opens no longer grows with every process ever run.

# Notes

Measured on fg-server2 on 2026-12-24, load about 20 on 24 cores; first readings, not a profile. (1) One detect job started 16:35:28 wrote its last line 135 s later; the keep job started at the same second had written nothing after about 150 s. Neither records its duration. (2) fgos metrics query over one hour took 5.2 s and opened 38,721 files under .fgos/observe/records, one pid-<N>.jsonl per process: 38,775 files, 311 MB, median 659 bytes, median age 15 days, 1,688 new in 24 h. The watcher definitions are metric queries too; how many times a tick reads that folder was not checked. (3) .fgos/runtime/scheduler/detect.log has 251 lines of claims: presence-unavailable: lock-busy after 10,000 ms, plus event-store-read-failed and git-wal-unreadable (p-r3th6yhciw). (4) fgos supervisor queue took 4.4 s, fgos backlog show 1.3 s, fgos identity machine 0.19 s. What is not known: how the 135 s divide between these; whether the event store itself is slow or only its lock is contended. Profile first, then fix the largest. Related: p-5hwg6mwj5z (the pulse itself is slow), p-r3th6yhciw, p-isgymk7mgn (one keeper pass ran over 8 minutes), p-visehu5hoy (a fast front for shared state).
