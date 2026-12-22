---
id: p-b2of3fofdk
title: A reviewer seat contract fault spends a fast-lane plan whole dispatch frame and its rejected claim is discarded
status: done
statusC: done
priority: P2
area: unplaced
workType: task
parent: p-7qit2fi37z
created: 2026-12-20
createdBy: supervisor:fgos-grb4@fg-server2
---

# Why

Coach report plans/reports/coach-261220-2303-mailbox-idle-head-seat-faults-and-owner-reaction.md, problem 2, seen on plan 261220-1505-fast-p-e3tmgbbeuw: run_result/writer.rs:370 writes a constant summary instead of the rejected agent-result.json and its schema error; the fault is charged to the case frame; the seat does not fail over to the next runner.roles.reviewer.prefer executor; a findings outcome whose findings all carry a disposition cannot reach plan-validated.

# Done when

A rejected seat claim and its schema error stay in the run dir; a seat contract fault does not use up the fast lane frame and fails over to the next reviewer executor; a findings outcome with every finding dispositioned reaches plan-validated.

# Notes

Neighbouring rows p-kijsxfuiy5 (failover on the credential path) and p-3garyquwvj. Help event f64757a95daf8864.
