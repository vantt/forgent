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

Seen again on fg-server2 on 2026-12-26, and here the keeper chose the route, not a lead. Between 07:27Z and 07:53Z, 13 review-item runs were dispatched for plan 261226-1233-drop-declared-files-from-land-and-sync: 6 in case wf-run-1798269537398-fcad6cfa while its implement-item run was still open, and 7 in case wf-run-1798269800867-0f47f8e7, which had no implement-item run. All 13 settled blocked (first unit-run-1798270048766-8760ceaa, last unit-run-1798271596547-6467b077). The plan's lead reports that they used up the 8 dispatches approved for each case, so its sync was refused frame-exhausted and it had to ask the owner for more runs (q-6jreeyxlru). The keeper builds the dispatch in capability_run_args in apps/fgos/src/wiring/supervision.rs, and it repeated the same activity about every 4 to 5 minutes after each blocked result, so a fix also has to stop the keeper from repeating a blocked review on an unchanged case.
