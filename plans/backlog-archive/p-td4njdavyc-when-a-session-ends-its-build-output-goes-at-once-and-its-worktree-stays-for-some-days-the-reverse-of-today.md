---
id: p-td4njdavyc
title: When a session ends its build output goes at once and its worktree stays for some days, the reverse of today
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

Owner, 2026-12-24, in the ds-tavwapf4xk chat: to be safe, a session that ends should lose its build output, and its worktree should be kept and removed after n days; today it is the other way round. Build output can always be made again; a worktree may hold something nobody copied. Today session finish removes a delivered worktree and its merged branch at once, while the head's build directory (<worktrees>/targets/head-<key>, often about 5 GB) stays until nothing was built in it for cleanup.ttlDays. On fg-server2 these directories held most of 208 GB when /data filled up.

# Done when

When a head's role has ended and no successor takes it over, its build directory is removed through the existing door, and so is build output inside its worktree. Its worktree and branch stay for a configured number of days, then a delivered one is removed; one with undelivered commits or uncommitted changes is never removed automatically, as today. The periodic sweep only catches what a crash left behind. A rotation to a successor keeps the build.

# Notes

Doors that exist: fgos worktree targets --reap (idle rule in packages/distribution/rust/src/targets.rs), tend_disk (apps/fgos/src/wiring/supervision.rs), session finish. Check the other door that removes a worktree at once, the land of a branch, against the same rule. Keeping worktrees longer costs disk: on 2026-12-24 several held 5 to 17 GB each, what fills them was not checked, so the build output inside them has to go for this to save space. The number of days is not decided; cleanup.ttlDays is 5 in this project. Not read: the code of session finish, only its help text. Related: p-4rx4bdlmka measures the wrong disk.
