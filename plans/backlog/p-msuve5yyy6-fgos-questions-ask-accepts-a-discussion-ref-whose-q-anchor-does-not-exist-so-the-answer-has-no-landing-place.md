---
id: p-msuve5yyy6
title: "fgos questions ask accepts a discussion ref whose #Q anchor does not exist, so the answer has no landing place"
status: proposed
area: questions
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-exd6@fg-server
---

# Why

Coach report plans/reports/coach-261221-1327-question-origin-and-fast-lane-withdrawals.md, problem 2: every coach question refs discussion:ds-abplbwphmm...#Q1-Q3, anchors that do not exist; answers end up only in commit messages and the spec that documents a changed value can keep the old one.

# Done when

fgos questions ask refuses question-unclear when a discussion:<dir>#Q<n> anchor is absent from that DISCUSSION.md; the coach skill asks with a ref that exists; docs/platform/supervision/spec.md states the watcher question default that core/config-standard/watcher.yaml holds.

# Notes

Ref check: packages/questions/rust/src/refcheck.rs. Step (a) of the coach finding (record q-k7ooonwdzc) is moot: the store shows it answered. Supervisor event ca3b219a7ca54ed2.
