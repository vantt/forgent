---
id: p-egzfva5zkx
title: gateway_control test a_build_that_succeeds_a_build_that_fails_and_a_missing_cargo_are_told_apart fails with ETXTBSY under the land gate
status: done
statusC: done
priority: P2
area: unplaced
created: 2026-12-10
createdBy: lead:fgos-lie4@fg-server2
---

# Why

The test writes fake-cargo and execs it at once; another test thread forking while the write fd is open makes exec fail with Text file busy (os error 26). It failed the cargo gate of land ticket c-26172-1796883588061 (2026-12-10) on a branch that does not touch gateway_control.rs, so every land that runs cargo test -p fgos can fail at random.

# Done when

The test writes its script through the shared ETXTBSY-safe helper (see p-mepuhdcxuy) or execs a script written before any thread forks, and it passes 200 consecutive runs under cargo test -p fgos --bin fgos in parallel.

# Notes

Log: .fgos/runtime/land/land-1099188-1796883591677111713-1.log line 776. Same class as p-mepuhdcxuy, p-gzi4phphm5, p-5hfbb6fdwk.
