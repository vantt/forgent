---
id: p-255ethjzzt
title: "Windows build: fgos-git calls libc and MetadataExt dev/ino with no cfg(unix) gate"
status: done
statusC: done
priority: P2
area: git
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-04
createdBy: lead:fgos-o3ok@fg-server2
---

# Why

holder-lock-cross-platform run 47245279507 (main 94000bec41, 2026-12-04), crates windows-latest, Rust tests: fgos-git lib fails with 7 errors on Windows (E0433 cannot find unix in os, cannot find crate libc, E0599 no method dev or ino on Metadata). process-containment run 47191507438, containment windows-latest, Clippy on Windows: fgos-process test targets containment_conformance and containment_windows fail with 5 errors each.

# Done when

fgos-git, and the fgos-process test targets containment_conformance and containment_windows, build on windows-latest in both workflows.

# Notes

Found by plan 261203-1922 criterion 4 (debt-ok). Distinct from p-j3hk6ybfvs (a macOS pre_exec import in fgos-run-supervisor). Related: p-ffz65fjo6u (Windows runtime support).
