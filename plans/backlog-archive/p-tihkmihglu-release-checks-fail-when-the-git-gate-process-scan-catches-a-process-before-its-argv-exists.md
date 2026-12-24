---
id: p-tihkmihglu
title: Release checks fail when the git gate process scan catches a process before its argv exists
status: done
statusC: done
priority: P1
area: holder-lock
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-s2uq@fg-server2
---

# Why

Release c-3760545-1796832368089 (2026-12-09, main 20fa4697af) failed checks on test/rust-host/fgctl-upgrade.test.mjs:337 with git-predecessor-writer-live: process scan incomplete: pid 799714 argv empty (still starting?). Row p-k4tf5aerpc (done) narrowed the same refusal for processes whose argv was readable; a process caught between fork and exec still has an empty argv and still refuses, so any test that drives upgrade or repair through the git gate can fail the full gate at random while other tests start processes (--test-concurrency=6). It blocks releases, and every plan phase waiting on a release.

# Done when

A release check does not fail because of a process the gate scan sees before its argv is readable: the scan re-reads an empty-argv process after a bounded wait before counting it unreadable, or the tests that drive the gate scope its scan to processes they own, and the owning test proves it.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3760545-1796832368089.log. Reason string source: packages/holder-lock/rust/src/route.rs:866. Prior row: p-k4tf5aerpc (its notes say a scan scope option is a new mechanism the owner picks under RUL104 (better, not bigger)). Owner question: q-fspfhwlxwz.
