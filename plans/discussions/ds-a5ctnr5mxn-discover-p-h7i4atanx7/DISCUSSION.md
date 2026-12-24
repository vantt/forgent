---
id: ds-a5ctnr5mxn
title: "Discovery: A fast plan can widen to a missing dotted path that later becomes a directory, and its branch land does not run the plan check"
status: settled
source:
  - p-h7i4atanx7
created: 2026-12-24
case: wf-run-1798134657748-45e267e6
---

# Discovery: A fast plan can widen to a missing dotted path that later becomes a directory, and its branch land does not run the plan check

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A missing path with a dot passes as one concrete file and then covers its whole subtree. A branch land judges only the plan-file guard and merge consent, never the fast-lane limits. A deleted extensionless file passes while it exists and is refused by any later judgment of the same footprint. The place to judge the real diff is the branch land's consent step, which already receives writes and deletes and can refuse with its own code.

## 4. Quyết định đã chốt

**D1**

> Read the item's 'land gate runs scripts/plan-contract-check.mjs' as stale: the script is deleted and land runs no gate. The goal (the branch land refuses, judged on the real diff) still holds.

**D2**

> Judge inside the land door's in-process consent step, on TrunkChange writes and deletes; do not restore a land gate or run a shell command (plan 261215-1220 stays).

**D3**

> Keep one copy of the smallness rules: reuse the coding pack's rules and the limits in plan-vocabulary.v1.json, with the same exclusions (the plan's own directory, generated files). A deleted path counts toward maxFiles and the guarded check, but is not refused for having no extension.

**D4**

> For planning: the land door names no domain key and starts no pack process today (apps/fgos/src/wiring/land.rs:8-11), so planning must choose how the consent step reaches the pack's rules.

**D5**

> For planning: the land finds the served plan by branch name (land_plan); a fast plan's branch that names no plan would escape the check. The limit is also per land, so planning must decide whether several lands of one plan count together.

## Hand-off

**Outcome (the item as written)**

> A fast plan can widen to a missing dotted path that later becomes a directory, and its branch land does not run the plan check
> 
> 
> # Why
> 
> Review of the fast-lane limit fix, 2026-12-16, read in code and not reproduced. The widen door counts a missing path whose last segment has a dot (for example packages/new.d) as one file. The branch may then add any number of files under it, also under a new contracts directory, because the land matches a footprint entry by prefix. The land gate runs scripts/plan-contract-check.mjs only when the landed paths touch the plan text, so a code-only branch land skips it and only the closing land refuses, when the code is already on main. Also: a fast plan that deletes an existing extensionless file passes the widen but is refused by the plan check on the land that carries plan.md.
> 
> # Done when
> 
> The land of a fast plan's branch is refused when its changed paths exceed maxFiles or touch a guarded path, judged on the real diff and not on the footprint text; deleting an existing extensionless file is accepted by both checks. Each has a test.
> 
> # Notes
> 
> Judging the real diff at the land door was a non-goal of plan 261213-0816-fast-lane-and-unblocking (it touches land.rs).

**Verify command**

> fgos coding test run --base origin/main

**Evidence**

> domains/coding/rust/src/plan/fast_lane.rs:170-176 - a missing path is refused only when its last segment has no dot
> packages/write-scope/src/lib.rs:183 - a plain entry matches itself and everything under it
> domains/coding/rust/src/plan/fast_lane.rs:140-145,160 - maxFiles and guarded globs are judged on footprint entries, not on a diff
> apps/fgos/src/wiring/land.rs:284-315 - the consent step asks only the plan-file guard and the human gate
> packages/land/rust/src/land.rs:1385-1406 - consent receives the branch diff's writes and deletes
> docs/platform/land/spec.md:37,41-44 - land runs no shell command; verification happens before the land
> .fgos/config.yaml:373-380 and domains/coding/pack.yaml:179 - pre-land `plan check --diff` judges only plans whose plan.md or phase files changed
> docs/platform/supervision/spec.md:379 - scripts/plan-contract-check.mjs was deleted on 2026-12-18
> apps/fgos/src/wiring/backlog_checkpoint.rs:654-689,721-728 - the widen door and the checkpoint share one fast-lane judge, and the checkpoint judges a widen again later
> domains/coding/rust/src/plan/fast_lane.rs:167-176 - after a deletion the extensionless path is Missing and refused

Source: p-h7i4atanx7

discussion: settled
