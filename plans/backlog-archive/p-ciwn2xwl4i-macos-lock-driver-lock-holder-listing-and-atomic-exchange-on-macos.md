---
id: p-ciwn2xwl4i
title: "macOS: lock driver, lock-holder listing and atomic exchange on macOS"
status: done
statusC: done
priority: P2
area: holder-lock
workType: task
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-x2in@fg-server2
---

# Why

macOS has no lock driver (borrow-unsupported), holder listing is Linux-only through /proc (holder-lock status.rs about 20 linux-only blocks, route.rs), tombstone place and prepare_tombstone_dir return Unsupported, and native_lock exchange uses Linux renameat2. About 8 macOS npm test failures plus fgos-workflow lock tests that hang on macOS (they are currently excluded from the macOS cargo test).

# Done when

Holders can be listed on macOS (libproc proc_pidinfo and proc_pidfdinfo), the tombstone fence and the exchange use renamex_np RENAME_SWAP, the borrowed-lock tests and the fgos-workflow lock tests run and pass on macOS, and the macOS exclusion of fgos-workflow is removed.

# Notes

Largest piece beyond the WAL: about 80-120 lines for the exchange plus a libproc based holder listing. The Windows side has the same missing holder listing; the status-read-never-holds-the-lock test is ignored on Windows today.
