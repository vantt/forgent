---
id: p-gh6ihriifc
title: "Under full-gate load a git read fails git-driver-io: No such file or directory (os error 2) in a random test"
status: proposed
priority: P2
area: git
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-mlw6@fg-server2
---

# Why

Two consecutive full gates on branch release-land-no-false-fail failed on one test each with the same refusal from packages/git/rust/src/driver.rs:207 (`git-driver-io: No such file or directory (os error 2)`), in different tests: release check c-58692-1796786887290 (npm, test/setup/instruction-projections.test.mjs 'in a linked worktree the staged projection files equal a fresh render', via authority.modelDir git read) and c-8960-1796790246093 (cargo, apps/fgos/src/wiring/mailbox_body.rs:779 'a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired'). Both pass alone and in a full crate rerun. The spawn of git fails ENOENT: likely the child's cwd or a temp dir under TMPDIR=/tmp/r or /var/tmp/r is removed by a concurrent test or sweep, or git is not on the child PATH. Each occurrence turns a whole 40-minute gate red for a non-code reason.

# Done when

The cause of the ENOENT spawn under gate load is measured (which path is missing: program, cwd or a file the child opens) and fixed at its cause; the refusal names which path was missing; a proof reproduces the missing-path case.

# Notes

Logs: .fgos/runtime/head-tickets/lead-forgent-261208-1813-releas-b7367/c-58692-1796786887290.log line 32150 and c-8960-1796790246093.log line 44981.
