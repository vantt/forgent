---
id: p-l7tqnmzss3
title: workflow propose refuses any writing slice in a crate with more than 30 tests (test-scan-too-wide), however small the slice
status: proposed
priority: P1
area: workflow
workType: task
discoveredFrom: p-zsy3fmbcpd
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-19
createdBy: lead:fgos-y4pj@fg-server2
---

# Why

A lead cannot open a writing case for a one-file change in fgos-questions or fgos-event-store: propose maps a changed .rs file to its whole crate (dir and name as search terms), finds 61 tests and refuses test-scan-too-wide (limit TEST_SCAN_TESTS = 30, packages/workflow/rust/src/propose/validate.rs). Cutting the slice cannot help, since the unit of the scan is the crate. Seen 2026-12-19 on plan 261219-0244-macos-event-store-writes phase 1; the relay bug p-a3pwwllx27 also hides the refusal from the lead (it reads as host-output-unreadable).

# Done when

A one-file writing slice in a crate with many tests proposes ok, with the crate's tests carried as its verify scope instead of a refusal; a test in packages/workflow/rust proves it.

# Notes

Read with the release binary outside the head socket: refusals [{code: test-scan-too-wide, detail: 61 tests exercise the code this slice changes (limit 30)}]. Docs, workflow yml and node-addon slices of the same plan propose ok.
