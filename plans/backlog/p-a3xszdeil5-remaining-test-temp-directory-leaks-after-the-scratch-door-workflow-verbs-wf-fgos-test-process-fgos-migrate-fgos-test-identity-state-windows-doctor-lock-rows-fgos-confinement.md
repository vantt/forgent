---
id: p-a3xszdeil5
title: "Remaining test temp-directory leaks after the Scratch door: workflow_verbs wf_*, fgos-test-* (process), fgos-migrate-*, fgos_test_identity_state_, windows_doctor_lock_rows, fgos-confinement"
status: proposed
area: process
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

p-r43eqo5vk7 moved eight creators onto fgos_process::test_support::Scratch. A run of the affected tests in a private TMPDIR still left: wf_*_project/_side/wf_login_store (apps/fgos/tests/workflow_verbs.rs fresh_dir), fgos-test-* (packages/process tests), fgos-migrate-* (migration tests), fgos_test_identity_state_<pid> (cli_tests identity_state_root, one per process), fgos-confinement, cc-socks. Each leaks one directory per test.

# Done when

A private-TMPDIR run of the crates owning these creators leaves 0 of these prefixes; each creator uses Scratch.

# Notes

Door: Scratch in packages/process/rust/src/test_support.rs (owning proof there). Not fixed because outside the eight prefixes of the original row.
