---
id: p-f7q7rngz7s
title: A run that merges main is refused when the correct merge deletes a conflicted file
status: wontfix
statusC: dropped
area: runner
workType: bug
created: 2026-12-25
createdBy: lead:fgos-f2gh@fg-server2
---

# Why

fgos run --sync main leaves a modify/delete conflict as a dirty file inside the unit's writes when main deleted a file the branch had changed. The correct resolution deletes the file, but settlement then refuses the run with policy-refusal:pre-existing-dirt-vanished (classify_pre_existing_dirt in packages/execution/rust/src/run_result/attribution.rs) and commits nothing. The dispatch is spent and a repeat is refused the same way. On 2026-12-24 this parked plan 261224-0717 until the owner made the merge commit by hand. Any branch that still changes a file main has deleted meets it.

# Done when

A --sync run whose worker resolves a modify/delete conflict by accepting main's deletion settles and commits the merge, proven by a test. A file inside writes that was dirty for any other reason and vanished is still refused pre-existing-dirt-vanished.

# Notes

Evidence: unit-run-1798115387708-ed44b272 (evidence.json, preExistingDirt), ticket c-33158-1798115377697, owner question q-cqegfcdael. Rule text: docs/platform/runner/contracts/unit-run-result.md, section Files dirty before the run.
