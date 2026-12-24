---
id: p-snxmbqhdd3
title: A discovery start refused for low disk still uses one of the item's three rounds, so a machine condition can strand a committed item at round-cap
status: proposed
area: supervision
workType: bug
created: 2026-12-24
createdBy: supervisor:fgos-jsge@fg-server
---

# Why

On 2026-12-24 item p-6gir6iutxi was raised needs-judgement round-cap for coding/discover. The keeper log names case wf-run-1798075770388-0122364f twice: once held-low-disk (19 GiB free, floor 20 GiB) and once a value-facts line that did not match the size and rigor. Cases wf-run-1798076158221-c4ef0252 and wf-run-1798076722840-f10ec0de were held for low disk in the same hour, so more items can end the same way. The log says the next start carries the case on, but every start attempt counts toward the cap for good (packages/supervision/rust/src/keeper.rs, the start history), so the keeper never starts the item again, and the supervisor persona may not run fgos workflow start (can-i answers ask).

# Done when

A start that a machine condition refused (held-low-disk and the like) uses no round of the item, and the keeper starts the item again once the condition clears; a run that did judge the request still counts; a test on the keeper's decision proves both.

# Notes

Found by the supervisor in the wake of 2026-12-24 08:36. Not checked: which attempts made up all three rounds; the log lines read name two for this case. p-6gir6iutxi needs one start by hand once disk is above the floor: fgos workflow start coding/discover --item p-6gir6iutxi. The value-facts mismatch (effort=S with size light and rigor high or standard) is a second, separate reason that ended two runs.
