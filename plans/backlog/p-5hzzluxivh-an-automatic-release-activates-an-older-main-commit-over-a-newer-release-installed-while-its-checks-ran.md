---
id: p-5hzzluxivh
title: an automatic release activates an older main commit over a newer release installed while its checks ran
status: proposed
area: distribution
workType: bug
created: 2026-12-30
createdBy: agent:claude-nq7s@fg-server2
---

# Why

On fg-server2, 2026-12-30: the release of 3196cd3a17 (sha256:90d9acb74b34) was installed by hand at about 11:52. At 11:54:28 sha256:9f42d01bac9c, built from the older commit 14613a13f5, became active over it, so plain fgos lost the fleet verb the owner had just been told was live. Nothing reported it. The activation is taken to be the keeper release, from its age and timing; the actor was not proven from a log.

# Done when

Activating a release whose source commit is an ancestor of the active one is refused or skipped with a reason, unless a rollback is asked for by name.

# Notes

Found by lead:FLEET; repaired by upgrading again from the newer build.
