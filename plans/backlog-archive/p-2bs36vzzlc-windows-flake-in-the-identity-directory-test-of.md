---
id: p-2bs36vzzlc
title: "Windows flake in the identity directory test of a dead holder replaced under the lock (identity, priority medium; source: lead:WINCUSTODY and lead:OPC, 2026-11-21 20:27)"
status: done
statusC: done
priority: P2
area: identity
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-11-21
---

# Why

`a_dead_holder_is_judged_and_replaced_only_under_the_directory_lock_so_a_rewrite_that_revived_it_survives` (`packages/identity/rust/tests/directory.rs:1823`) failed with "the dead holder was removed without the lock" in the windows-latest focused tests of run 44906548688. OPC's reading: after a 300 ms sleep the test takes `read_dir().next()` as the one entry file, but the directory can hold another file at that moment, and Windows lists entries in a different order. The Git custody plan for Windows did not touch identity.

# Done when

The test picks the holder's entry file by name or content, never by listing order, and waits on a condition instead of a fixed sleep; windows-latest focused tests pass it repeatedly.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

2026-12-03: Fixed in plan 261202-1059 (phases 2, 3); the lock-status tests pass on windows-latest in https://github.com/vantt/forgent/actions/runs/47007674632/job/143917068755; the directory test is not yet proven on Windows because focused tests (windows-latest) fails at its release build.
