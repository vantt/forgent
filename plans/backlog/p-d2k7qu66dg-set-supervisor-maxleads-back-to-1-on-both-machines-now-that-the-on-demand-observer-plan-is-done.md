---
id: p-d2k7qu66dg
title: Set supervisor.maxLeads back to 1 on both machines now that the on-demand observer plan is done
status: proposed
area: supervision
workType: task
notBefore: 2027-01-01T03:00:00Z
waitingOn: owner:supervisor
created: 2026-12-30
createdBy: supervisor:fgos-o5th@fg-server2
---

# Why

The owner allowed one extra lead slot only until plan 261229-1144-on-demand-observer was done (q-zyjkkxwsp4). The plan is done, but the main checkout of fg-server2 still holds an uncommitted maxLeads of 2, and a confined supervisor cannot write config (config-write-confined).

# Done when

fgos config show --path supervisor.maxLeads answers 1 in the main checkout of fg-server2 and of fg-server.

# Notes

The committed value on main is already 1. On 2026-12-30 the supervisor mailed lead:SUPERVISOR on fg-server2 (d6a869ef2d8465ba) with the exact command: fgos config set supervisor.maxLeads 1 --reason "owner answer q-zyjkkxwsp4: the observer plan is done". The value on fg-server was not checked.

2026-12-31 13:05 (+07): fg-server2 reads 1. The supervisor set it with fgos config patch, which its grant allows; config set is the verb that is refused. The change is in the main checkout, uncommitted, and equals the value committed on main. fg-server is still not checked: Mails to claude-kzys@fg-server and claude-lnvo@fg-server were both refused, so nobody there has been asked.
2026-12-31 13:16 (+07): fgos config show --path supervisor.maxLeads answers 1 in the main checkout of fg-server too, so both machines now read 1.
