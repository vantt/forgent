---
id: p-ovimsbhdlh
title: "Live proof for fgosd: pulses return after a reboot, after a Windows logon, and it lives 24 hours"
status: proposed
area: runner
workType: task
notBefore: 2026-12-29T02:00:00Z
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
