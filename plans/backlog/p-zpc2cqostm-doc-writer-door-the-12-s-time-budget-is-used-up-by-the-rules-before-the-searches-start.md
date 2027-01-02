---
id: p-zpc2cqostm
title: "doc-writer-door: the 12 s time budget is used up by the rules before the searches start"
status: proposed
area: documentation
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

Measured during plan 261127-1003-h2-step2-core-write-door: the 12 s budget of fgos doc locate and the checks that search is spent reading the rules and opening the index, so the searches themselves start with little or nothing left and the check answers search-incomplete.

# Done when

The budget is spent on the searches: the rule read and the index open are measured, and either the budget counts from after them or their cost is cut; a measurement on the real corpus shows the searches complete.

# Notes

Phase 6 of the plan (measure) is the place to take the figures. Code: packages/documentation/rust/src/doc_checks/ and apps/fgos/src/wiring/doc_locate.rs.

## Evidence (2027-01-01)

The doc-check hook at commit time runs under the same 12 s budget and is reported as timing out when the rules read and index open take the budget before the searches start, which matches the Why above. No new timing figure was taken in this note: the only run done alongside it (test/git/e2e-consumer-noncoding.test.mjs in a clean worktree, see p-bmpwpehwtl) does not exercise doc check, so the measured split between rule read, index open and searches is still owed to the measure step in Notes.
