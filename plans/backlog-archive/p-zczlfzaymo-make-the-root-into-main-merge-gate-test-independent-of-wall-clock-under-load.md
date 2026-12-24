---
id: p-zczlfzaymo
title: Make the root-into-main merge-gate test independent of wall-clock under load
status: wontfix
statusC: dropped
priority: P1
area: git
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-11
createdBy: secretary:fgos-utxo@fg-server2
---

# Why

test/direct/merge-gate.test.mjs:131 (verify runs under the trunk merge slot without the main checkout mutex) fails with 'verify never started' after 21 s under load or low disk, and stops releases from main. Same flaky-timing family as done row p-3s3x2sjk7e.

# Done when

The test proves the behaviour without a wall-clock wait, and passes under load.

# Notes

Evidence: release ticket c-459533-1796938425997, log .fgos/runtime/head-tickets/supervisor-forgent/ line 6630.
