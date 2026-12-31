---
id: p-ovimsbhdlh
title: "Live proof for fgosd: pulses return after a reboot, after a Windows logon, and it lives 24 hours"
status: proposed
area: runner
workType: task
notBefore: 2026-12-31T05:10:00Z
waitingOn: owner:supervisor
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Criteria 12, 13 and 18 of plans/261224-1547-fgosd-machine-daemon can only be measured on the activated release on real machines.

# Done when

Recorded: pulses come back by themselves after a reboot of fg-server2; on a real Windows machine they come back after logging in with no window shown; over 24 hours on fg-server2 fgosd never dies by itself and its private memory grows by at most 1 MB.

# Notes

fgosd on fg-server2 was activated on 2026-12-25.
2026-12-27 13:02 +07: not measured. The supervisor on fg-server cannot read fg-server2 or a Windows machine; the 24-hour, reboot and logon proofs must be taken there.
Measured 2026-12-29 09:07 +07 on fg-server2 by head:supervisor-forgent, from fgosd.log and status.json. The guard (pid 2062179) has lived since 2026-12-25T03:18Z. The worker ended itself once: 2026-12-26T18:50:31Z 'worker hung, ending', exit status 95; the guard started a new one 0.1 s later. That next worker lived 30 hours (2026-12-26T18:50Z to 2026-12-28T00:56Z) and ended by a stop or replacement; its memory was not recorded. The current worker started 2026-12-28T18:27:57Z: memoryStartBytes 655360, memoryBytes 307200 after 7.6 hours, no problems, so no growth so far. Its 24 hours end 2026-12-29T18:28Z if no release replaces it. Not measured: reboot (none since 2026-12-22) and Windows logon.
Measured 2026-12-30 01:32 +07 on fg-server2 by head:supervisor-forgent, from fgosd.log and status.json. Living: the guard (pid 2062179) has run since 2026-12-25T03:18Z. Since the hang of 2026-12-26T18:50:31Z (71 hours) no worker ended by itself; every end in the log is a stop or a replacement. Memory over 24 hours: still not measured, because replacements ended the worker of 2026-12-28T18:27:57Z after 15.8 hours and two more after it. The current worker (pid 3072076) started 2026-12-29T14:00:50Z: memoryStartBytes 774144, memoryBytes 258048 after 4.5 hours, no problems. Its 24 hours end 2026-12-30T14:01Z if nothing replaces it. Not measured: reboot (none since 2026-12-22) and Windows logon.
Measured 2026-12-30 21:08 +07 on fg-server2 by head:supervisor-forgent, from fgosd.log and status.json. Living: the guard (pid 2062179) has run since 2026-12-25T03:18Z, and since the hang of 2026-12-26T18:50:31Z no worker ended by itself; every end in the log is a stop or a replacement. Memory over 24 hours: still not measured, because a replacement ended the worker of 2026-12-29T14:00:50Z after 14.9 hours (2026-12-30T04:51:54Z) and the next one after 11 minutes. The current worker (pid 2065595) started 2026-12-30T05:04:33Z: memoryStartBytes 266240, memoryBytes 442368 after 9.1 hours, no problems. Its 24 hours end 2026-12-31T05:05Z if nothing replaces it. Not measured: reboot (none since 2026-12-22) and Windows logon.
Measured 2026-12-31 12:11 +07 on fg-server2 by head:supervisor-forgent, from fgosd.log and status.json. The 24-hour part is proven: one worker (pid 2065595) ran from 2026-12-30T05:04:33Z to the reading at 2026-12-31T05:11:52Z (24.1 hours) without ending, no problems, memoryStartBytes 266240, memoryBytes 450560, so it grew by about 180 KB against the limit of 1 MB. Not measured: reboot of fg-server2 (none since 2026-12-22) and Windows logon; both need a person at the machine.
