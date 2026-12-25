---
id: p-lhy2h66e5n
title: The deliver workflow admits review-item before any candidate diff exists, so the review run always settles blocked
status: proposed
area: coding
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-uedv@fg-server
---

# Why

In domains/coding/workflows/deliver.yaml review-item has entry [plan-validated], and the plan-validated decision lists it under mayInstead, while the must rule review-cites-diff-and-verify needs child-verified. The host therefore accepts a review with nothing to review. In case wf-run-1798220395242-535d186a (plan 261225-2308-fast-p-xlsrv65xxn) three review-item runs were dispatched on 2026-12-25 before implement-item had produced a diff (units 1798220584760, 1798220806421, 1798221179424). Each settled blocked, spent one of the case's 12 approved dispatches and woke the supervisor for nothing.

# Done when

In a coding/deliver case with no candidate diff, a review-item dispatch is refused before a worker starts and before a dispatch is counted, with a refusal that names what is missing. A review-item dispatch on a case whose child has a committed diff is still admitted.

# Notes

Seen from the supervisor's side only; why the lead chose the route was not checked. Moving the entry to child-verified may be too strict: a review was also wanted after a commit whose verify receipt had not been accepted, so check that case first.
