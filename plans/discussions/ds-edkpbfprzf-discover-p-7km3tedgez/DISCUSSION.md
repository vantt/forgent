---
id: ds-edkpbfprzf
title: "Discovery: Keeper session starts fail with session-start-exit-2 about 14 times a day"
status: settled
source:
  - p-7km3tedgez
created: 2026-12-24
case: wf-run-1798117544304-d7183622
---

# Discovery: Keeper session starts fail with session-start-exit-2 about 14 times a day

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both halves of Done when are met on main. Plan 261220-1401 phase 01 made a failed head start record the start door's code and message. The three recent start-failed wake records in this checkout (2026-12-22 to 12-24) all name held-low-disk (19 GiB free, floor 20 GiB), which has its own rows. No new code is needed for this item; it is kept open for the one-day live proof of that plan's criterion 13, which this run did not certify.

## 4. Quyết định đã chốt

**D1**

> Do not reimplement cause recording; it landed with plan 261220-1401 phase 01.

**D2**

> Leave the disk-floor fix to p-isgymk7mgn, p-j6efolzwqg and p-4rx4bdlmka, not to this item.

**D3**

> Close the row only after the live proof of criterion 13 shows every failed start naming its cause.

**D4**

> The bare start-refused failures of 2026-12-17 are not attributed to any cause; low disk is only a hypothesis for them.

## Hand-off

**Outcome (the item as written)**

> Keeper session starts fail with session-start-exit-2 about 14 times a day
> 
> 
> # Why
> 
> The independent periodic review run unit-run-1796796618270-a08c25a8 (2026-12-09) counted 14 supervisor wakes in 24h ending start-failed with session-start-exit-2, and 12 supervision.keeper-raise events keeper-failed:session-start-exit-2, the latest 2026-12-09T04:08:44Z for plans/261208-1813-no-waiting-on-people. Two discussions (ds-aj3jnoasai, ds-gkn2smvs5h) hit round-cap after this same failure, so planners never started. The exit code carries no cause, so nobody can tell which refusal it was.
> 
> # Done when
> 
> A failed keeper session start records the start door's refusal code and reason instead of a bare exit-2, and the recurring cause found that way is fixed or has its own row.
> 
> # Notes
> 
> Evidence: fgos metrics query --kind fgos.supervisor.wake --since -24h; supervision.keeper-raise events in the project stream.
> 
> 2026-12-17, fg-server2: much more frequent, and the code is now `start-refused` with no cause text. `fgos metrics query --kind fgos.supervisor.wake --since -24h --by fgos.supervisor.outcome,fgos.supervisor.error` gave 71 start-failed / start-refused against 12 started. From 18:06 to 19:30 (+07) seven starts in a row were refused (head-supervisor-forgent-2163 to 2169) while four events waited; 2170 started at 19:30. Starts 2145 to 2160 left the same trace: a run directory with no file in it. `start-refused` is returned from several places in apps/fgos/src/wiring/head_session/start.rs, some with a message, and that message is not in the wake record.
> 
> Two things hide the outage. The watcher tick logs `woke-supervisor (active)` on ticks whose wake outcome was backoff or start-failed, and the queue event says only "the supervisor could not be started". The cause is not established; free disk was about 20 GiB that day, equal to the configured floor of 20, which is worth checking first. Row p-we3cctiv5r was a duplicate of this one.

**Verify command**

> cargo test -p fgos --bin fgos supervision

**Evidence**

> apps/fgos/src/wiring/supervision.rs:1924 - refusal_code_of returns the code followed by the host's message on one bounded line
> apps/fgos/src/wiring/supervision.rs:1596 - HostStart::start returns that string for a failed session start
> packages/supervision/rust/src/wake.rs:585 - the fgos.supervisor.wake span records the StartFailed string as its error
> apps/fgos/src/wiring/head_session/start.rs:623 - a launch refusal is start-refused with the launch error's message
> packages/process/rust/src/facts.rs:502 - held-low-disk is produced when free disk is below the floor
> .fgos/observe/records/pid-843120.jsonl - 2026-12-24T07:45:55Z wake start-failed, start-refused: held-low-disk: 19 GiB free, floor 20 GiB
> plans/261220-1401-orchestration-reacts-faster/reports/closing.md - p-7km3tedgez is named debt for criterion 13, [core][live-proof: supervisor]
> packages/supervision/rust/src/keep.rs:391 - a refused wake is counted as having woken nobody
> plans/backlog/p-isgymk7mgn-the-keeper-s-disk-trim-waits-behind-the-discoveries-of-the-same-pass-so-lands-and-session-starts-stay-refused-for-minutes-while-idle-caches-could-be-freed.md:13 - session starts were refused held-low-disk on 2026-12-24; status proposed

Source: p-7km3tedgez

discussion: settled
