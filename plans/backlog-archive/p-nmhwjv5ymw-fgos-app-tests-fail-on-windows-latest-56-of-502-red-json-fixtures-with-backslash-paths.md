---
id: p-nmhwjv5ymw
title: "fgos app tests fail on windows-latest: 56 of 502 red, JSON fixtures with backslash paths"
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

`cross-os (windows-latest)` fails the `cargo test` step with `test result: FAILED. 446 passed; 56 failed` in the `apps/fgos` crate on main 3e6e9ca6ae (for example `wiring::dispatch_subs::tests::*`, `wiring::authority::tests::*`, `help::tests::the_manifest_file_is_the_serializer_output_...`). A representative panic is `apps\fgos\src\wiring\dispatch_subs\tests.rs:74:78: called Result::unwrap() on an Err value: Error("invalid escape", line: 1, column: 39)`, which looks like backslash Windows paths spliced into JSON fixtures. Because the cargo step fails, the npm test steps never run on that OS.

# Done when

The apps/fgos tests pass on windows-latest, or the failing set is named and each failing test is skipped on Windows with a recorded reason.

# Notes

No open row names the apps/fgos crate; the nearest row p-5zpg2d67jq covers other crates (fgos-git, fgos-distribution, windows_job). Diagnosis: plans/reports/general-purpose-261211-1057-ci-main-3e6e9ca6ae-diagnosis.md, final update.
