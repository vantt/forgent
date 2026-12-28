---
id: p-m7dvvrhbox
title: Retired heads keep their cargo build directories, about 24 GB on fg-server, although session stop should free them at once
status: wontfix
statusC: dropped
area: session-host
workType: task
mergedInto: p-j6efolzwqg
created: 2026-12-26
createdBy: supervisor:fgos-n75u@fg-server
---

# Why

Measured 2026-12-26 19:50 on fg-server with 20484 MiB free, 4 MiB above the 20 GiB floor that refuses runs. Seven head build directories under forgent-worktrees/targets belong to heads that fgos session list shows as retired. Five hold 2.6 to 5.2 GB each (shaper ds-mcynuqd6k2, ds-qnop6dswnm, ds-v3czqvjstq, ds-leptpmztsc, ds-fqhmkoyquu) and two about 0.6 GB each (shaper ds-4aq4mke22c, lead 261224-0746). The ready-plan rule says session stop frees a head's build directory at once. Some were retired more than 24 hours earlier, so the space is not coming back by itself.

# Done when

The cause is known for each way a head can end (stop, finish, rotate, crash or a reboot). A head that ends by any of them has its build directory freed at once or by the next keeper run, and one that cannot be freed is named with a reason. On fg-server no retired head holds build output. A test at the owner of the cleanup covers a head that ended without session stop.

# Notes

Not checked: how each of the seven heads ended, and whether the free was tried and failed. Six other heads that are live and idle hold about 5 GB each, which is a separate choice. Related: p-khgtqedkk5 (reap counts a live head's target as closed), p-v5hxptprim (main checkout build output), p-o63guh5vrp. Delete nothing by hand (rule destructive-cleanup).
