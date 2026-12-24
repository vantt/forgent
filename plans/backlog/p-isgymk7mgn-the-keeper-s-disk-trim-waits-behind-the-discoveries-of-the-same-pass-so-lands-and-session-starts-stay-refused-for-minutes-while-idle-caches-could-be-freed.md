---
id: p-isgymk7mgn
title: The keeper's disk trim waits behind the discoveries of the same pass, so lands and session starts stay refused for minutes while idle caches could be freed
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-feen@fg-server
---

# Why

On fg-server on 2026-12-24 a verification build took free disk below the 20 GiB floor at about 07:39. Session starts and a land were refused held-low-disk. Free space then fell to 15 GiB, and the keeper freed the idle release cache only at 07:50 (15 GiB to 30 GiB in seconds). In between, one keeper pass ran for over 8 minutes, with fgos workflow start coding/discover for one item after another in the foreground. Two of those discoveries were themselves refused for low disk.

# Done when

When free disk is below the floor, a keeper pass trims the idle caches before it starts or waits for a discovery. One test proves the order.

# Notes

The release cache held 43 GB and the seat cache 28 GB. The cache directories also show a change at 07:41 that took free space back to about 20 GiB for a short time; its cause was not established. Code: trim_land_target in apps/fgos/src/wiring/worktree.rs, tend_disk in apps/fgos/src/wiring/supervision.rs. Friction: rnd:0d46d6560810737b56058d65f8c8fddf.
