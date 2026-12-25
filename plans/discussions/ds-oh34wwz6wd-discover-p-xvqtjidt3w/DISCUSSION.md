---
id: ds-oh34wwz6wd
title: "Discovery: macOS CI leg: read the first main run of npm test and list each remaining failure with its owning row"
status: settled
source:
  - p-xvqtjidt3w
created: 2026-12-25
case: wf-run-1798168995639-513f7993
---

# Discovery: macOS CI leg: read the first main run of npm test and list each remaining failure with its owning row

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Read the first main CI run carrying plan 261217-2011 whose cross-os (macos-latest) job reaches npm test, then record in reports/macos-leg-after.md either a green step or each remaining failure with its cause and owning backlog row. The CI run itself was not read in discovery (gh needs approval in this seat).

## 4. Quyết định đã chốt

**D1**

> The deliverable is the report only; fixing the listed failures belongs to their owning rows.

**D2**

> A run whose npm test step was skipped, for example because cargo test failed first, does not satisfy the done condition: name it in the report and use the first run where npm test ran.

**D3**

> A failure with no owning row is reported as discovered work so a row can be opened; the worker does not write the backlog.

## Hand-off

**Outcome (the item as written)**

> macOS CI leg: read the first main run of npm test and list each remaining failure with its owning row
> 
> 
> # Why
> 
> The macOS node-suite plan landed with its live-proof criterion open: only a CI run of main on macOS-latest shows whether the npm test step now runs to the end. The git WAL gap was lifted from the gap table at land, so the former git-wal tests now show their real macOS cause.
> 
> # Done when
> 
> On the first main CI run that carries the plan, cross-os (macos-latest) runs its npm test step to the end, and the step is green or each remaining failure is listed in plans/261217-2011-macos-node-suite-portable/reports/macos-leg-after.md with its cause and the backlog row that owns it.
> 
> # Notes
> 
> Source: plan 261217-2011-macos-node-suite-portable criterion 7 (live-proof, owner: the plan's lead). Gap table: test/helpers/macos-gaps.mjs; deleting a gap's line lifts its tests.

**Verify command**

> grep -qE '[0-9]{11}' plans/261217-2011-macos-node-suite-portable/reports/macos-leg-after.md

**Evidence**

> plans/261217-2011-macos-node-suite-portable/plan.md:124 - criterion 7 states the run, the job, the step and the report path
> plans/261217-2011-macos-node-suite-portable/plan.md:4 - the plan's status is done
> .github/workflows/ci.yml:373 - job cross-os-macos, name cross-os (macos-latest), needs test and rust-workspace
> .github/workflows/ci.yml:418 - cargo test runs the whole workspace before npm test (line 428), and npm test has no if: always()
> .github/workflows/ci.yml:10 - pull requests that change only plans/** do not start a run, and line 7 says the same for pushes to main
> test/helpers/macos-gaps.mjs:16 - MACOS_GAPS still lists event-store, lock-driver and confinement; git-wal is absent
> plans/261217-2011-macos-node-suite-portable/reports - macos-leg-after.md does not exist yet

Source: p-xvqtjidt3w

discussion: settled
