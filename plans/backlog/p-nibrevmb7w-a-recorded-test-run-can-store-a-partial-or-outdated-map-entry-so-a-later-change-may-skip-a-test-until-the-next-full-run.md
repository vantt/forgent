---
id: p-nibrevmb7w
title: A recorded test run can store a partial or outdated map entry, so a later change may skip a test until the next full run
status: proposed
area: work-item
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

Found by review of verify-speed-b (2026-12-31), by reading the merge code; the nightly full run now records, so both paths can be reached every night. (1) A killed node test runner: files not named as failed are merged as passed, and a file whose main process never wrote its record keeps only its children's partial record. (2) A merged entry keeps the old full-run sha, which the selector uses to decide whether an import is new: an import removed and added again, or a record made at an older tip than a newer refresh, can leave a test unselected.

# Done when

A run that did not finish merges no partial entry, and entries recorded at a tree that does not descend from the map's commit are not merged, each proven by a test.

# Notes

Code: domains/coding/rust/src/test/run.rs merge_recorded; depmap.rs merge; node.rs import edges. Bounded by the daily full run, which runs every test. Proposed owner: head:supervisor-forgent.
