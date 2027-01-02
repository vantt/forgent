---
id: p-m3lbcggmdu
title: The 20 GiB disk floor holds every worker start once a small tmpfs /tmp has about 3 GiB in use
status: proposed
area: supervision
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-22bd@fg-server2
---

# Why

On 2026-12-29 on fg-server2 two worker starts of plan 261229-1210-fleet-coordination were held because /tmp had about 18 GiB free, under supervisor.diskFreeFloorGb 20, while the main disk had 55 GiB free. /tmp there is a tmpfs of 23895720 KiB (22.8 GiB, half of memory), so about 3 GiB of scratch files, in memory and not on disk, stops every worker start whose build directory or temporary directory resolves to it. The floor was raised from its default of 2 for the main disk; the config text itself says the default is low so a tmpfs is not held.

# Done when

With the floor set for the main disk, a worker start whose temporary directory is on a filesystem smaller than about twice the floor is judged by a limit that fits that filesystem, a real shortage there still holds the start, and the refusal names the filesystem, the measured free space and the limit. One owning test proves the hold and the admit case.

# Notes

Seen by a supervisor wake 2026-12-29 14:43Z: runs unit-run-1798555421600-5769ad6d and unit-run-1798555420492-af1cbec2, both settled execution-failure with infrastructureReason run-error, which does not name the floor; the 18 GiB reading is the lead's. Setting TMPDIR to a directory on the main disk is not a workaround today: the value reaches the worker sandbox, where that path is read-only, and the worker CLI exits with EROFS (runs unit-run-1798555360265-7397b071 and unit-run-1798555361647-d67df39f). Related, different: p-hpxdx4w2rf (floor for test runs), p-j6efolzwqg (cargo directory per head).
