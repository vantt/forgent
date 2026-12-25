---
id: ds-oaqastdxt4
title: "Discovery: `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by plan 261118-1045)"
status: settled
source:
  - p-rk25cfw4ct
created: 2026-12-24
case: wf-run-1798150177302-1aa6f15a
---

# Discovery: `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by plan 261118-1045)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The second landing path this item describes no longer exists. Commit 4b667b497c (2026-12-16) deleted src/runner/merge.mjs, the approve, sync-root and merge verbs and their tests; landing goes through fgos land (apps/fgos/src/wiring/land.rs into packages/land/rust/src/land.rs). The item's paths are stale, including packages/supervision/rust/src/land.rs. What is left is correcting three spec sentences, then closing the row as already delivered.

## 4. Quyết định đã chốt

**D1**

> Do not recreate or rewire landRunnerItem: it was removed on purpose, because the merge cluster had no caller left (commit message of 4b667b497c).

**D2**

> No code change is needed; the remaining work is to correct docs/platform/git/spec.md:405 and docs/platform/workflow/spec.md:376 and :888 to name fgos land. Dated history entries that already mark the deletion stay as they are.

**D3**

> The row's done condition is met by that earlier deletion; how the row is closed (it needs a plan citing it) is the dispatcher's step.

## Hand-off

**Outcome (the item as written)**

> `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by plan 261118-1045)
> 
> 
> # Why
> 
> `fgos land` composes the Git ports in `packages/supervision/rust/src/land.rs`; the runner's Work-item merge keeps a second landing path.
> 
> # Done when
> 
> `landRunnerItem` calls the landing use case and its own path is deleted in the same change, with every caller moved.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> test ! -e src/runner/merge.mjs && ! git grep -n -E '(through|hoặc) .landRunnerItem' -- docs/platform

**Evidence**

> git show --stat 4b667b497c - src/runner/merge.mjs (1144 lines) and test/runner/merge-land.test.mjs deleted; message says the Node merge cluster has no caller left
> git grep over packages apps scripts - no landRunnerItem, land_runner or merge.mjs code caller; git ls-files src returns nothing
> packages/land/rust/src/land.rs:343 - pub fn land is the landing use case
> apps/fgos/src/wiring/supervision.rs:22 - supervision uses fgos_land::land::LandCommand
> test/git/e2e-consumer-noncoding.test.mjs:92 - a unit branch is landed by the land door (fgos land), as for a coding unit
> git grep publishLand|prepareLand|publish_land|prepare_land over *.mjs - no Node caller of the addon's landing
> docs/platform/git/spec.md:405 - still says a Workflow unit's branch lands through landRunnerItem
> docs/platform/workflow/spec.md:376 - RUL-WF-36 still names landRunnerItem as a merge door
> docs/platform/workflow/spec.md:888 - still names landRunnerItem as a way into trunk

Source: p-rk25cfw4ct

discussion: settled
