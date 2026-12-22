---
id: p-5ofiiuacok
title: Extract the Work verb use cases out of bin/fgos.mjs into Rust
status: done
statusC: done
priority: P2
area: work-item
workType: task
parent: p-3ulx4375vx
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-12
createdBy: supervisor:fgos-iaob@fg-server2
---

# Why

The Work verbs add (bin/fgos.mjs:829), submit (:948), cleanup (:1167), take (:2564) and return (:2734) run inline with no use-case function, so their CLI-spawn test cases cannot move down to direct use-case tests; test/cli/fgos-return costs 92 s and fgos-claim 41 s CPU. Design principle 4 sends new foundation code to Rust.

# Done when

Each of the five verbs calls a use-case function (in Rust), and the business cases of test/cli/fgos-return and fgos-claim move to direct use-case tests, leaving one CLI parity test per verb.

# Notes

Raised by plan 261020-1757 (test governance phases 2-3) as coordination-help d3a6efb9f96baafd. Evidence: plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4d-cli-direct.md
