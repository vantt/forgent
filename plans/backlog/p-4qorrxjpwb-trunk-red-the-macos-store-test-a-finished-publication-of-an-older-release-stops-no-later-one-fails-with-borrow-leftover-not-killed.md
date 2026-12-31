---
id: p-4qorrxjpwb
title: "Trunk red: the macOS Store test a_finished_publication_of_an_older_release_stops_no_later_one fails with borrow-leftover-not-killed"
status: proposed
area: process
workType: bug
created: 2026-12-29
createdBy: agent:claude-nq7s@fg-server2
---

# Why

GitHub run 52497958910 (store-macos, commit 0ae9924f8b) fails at packages/store/rust/git/tests/place.rs:331: the push answers RecoveryRequired, cause borrow-leftover-not-killed. Earlier macOS runs of this job were cancelled, so CI had not reported it. Neither the test nor the Git driver was changed by that land.

# Done when

The test passes on macOS in ten consecutive store-macos runs, or the cause is shown to be in the fixture and fixed there; the cause is written on the row.

# Notes

Related: p-f2bllhvhxm (macOS publication-borrow-unavailable). Owner: supervisor.
