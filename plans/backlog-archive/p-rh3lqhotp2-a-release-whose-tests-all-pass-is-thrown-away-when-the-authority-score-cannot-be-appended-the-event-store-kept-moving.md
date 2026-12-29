---
id: p-rh3lqhotp2
title: "A release whose tests all pass is thrown away when the authority score cannot be appended: the event store kept moving"
status: done
statusC: done
area: coding-pack
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-da2i@fg-server2
---

# Why

Release ticket c-1169642-1798065132593 (fg-server2, 2026-12-24) ran 19m56s, its tests passed, then `fgos coding authority check --all --record` exited 1 with `the score could not be written: the event store kept moving`, so the outcome was checks-failed. Two earlier release logs on this machine end the same way: c-256571-1796909546376 and c-2843860-1796962462097. `record` in domains/coding/rust/src/authority/score.rs gives up after a fixed number of stale appends.

# Done when

A lost append race while recording the score does not fail a release whose checks passed: the write either succeeds under ordinary concurrent writers, or its loss is reported without a failing exit. A real authority violation still fails the check. An owning test covers a store that moves during the record.

# Notes

The cause of the movement was not proven; other heads were writing at the time. Constant in the source: 18:const APPEND_ATTEMPTS: usize = 8;. p-kwhf2xc2mi describes the same message on 2026-12-10 beside a vanished mirror ref, which was not checked this time.
