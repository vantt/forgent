---
id: p-uaodratg6d
title: fgos-git does not compile on Windows
status: done
statusC: done
priority: P2
area: git
mergedInto: p-255ethjzzt
created: 2026-12-05
createdBy: secretary:fgos-6rku@fg-server2
---

# Why

wal.rs same_entry (lines 3567-3570) uses the Unix-only std::os::unix::fs::MetadataExt, and driver.rs:1771 uses libc::EACCES and libc::EROFS without cfg gates. Found by the Windows leg of the advisory cross-os CI stage (run https://github.com/vantt/forgent/actions/runs/47496882529, evidence in plans/261204-2320-stabilize-land-heads-units/reports/phase-08-ci-macos-windows-stage.md). It predates that plan.

# Done when

The cross-os (windows-latest) leg compiles the fgos-git crate.

# Notes

Asked for by the lead of plan 261204-2320 as the debt-ok part of its criterion 8.
