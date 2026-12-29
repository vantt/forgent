---
id: p-7un4dbrpoo
title: "One machine measurement: free space per filesystem and the other resources, read by the start gate and the keeper, with a warning before a filesystem fills"
status: proposed
area: supervision
workType: task
source:
  - discussion:ds-pp3bny47xi
dependsOn:
  - p-7uqio5zlge
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-29
createdBy: agent:claude-gmzk@fg-server2
---

# Why

Three places read disk space, each its own way: the measure job reads only the main checkout (run_measure), the keeper reads the declared build directories (disk_protected_dirs), the start gate reads start_write_dirs. None keeps a figure per filesystem, none reads /tmp, inodes or the user quota, and nothing warns before a floor is crossed. On 2026-12-29 the /tmp quota of fg-server2 ran out with no warning.

# Done when

One measurement records free bytes and inodes (and the user quota where one applies) once for each filesystem that holds a declared directory, /tmp included; the start gate and the keeper decide from it; a warning is raised before a floor is crossed; each directory fgOS writes to is declared by the component that owns it, and a test fails on an undeclared one. Proofs own each behaviour.

# Notes

Settled with the owner on 2026-12-29: (1) one measurement, read by the keeper and the start gate (option A over keeping three readers). (2) Measured per filesystem, once each, only filesystems fgOS writes to. Proposed by the agent and not objected to: (3) the every-minute measurement takes only cheap figures and walks no directory tree; (4) the component that writes a directory declares it (extend Convention buildDirectories, no new list). Open for shaping: how old a sample may be before the start gate measures itself; who measures whose paths when one machine serves several projects (measure skips when another project just sampled); warning thresholds and recipient; the declaration shape with owner and cleanup door. New cleanup doors for directories that have none are a later plan. Prior art: ds-wp7ibx6xtx and plan 261222-1321 (measure job), p-kvqp2ih4mf, plan 261227-1520 (floor per filesystem), p-doniwoyqn7 (watcher and keeper boundary). Related open rows: p-54ilseqmjr, p-krvypnakvz, p-isgymk7mgn, p-koquzbgoiq.
