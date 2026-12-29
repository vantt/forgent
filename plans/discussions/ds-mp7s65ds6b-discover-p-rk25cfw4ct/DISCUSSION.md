---
id: ds-mp7s65ds6b
title: "Discovery: `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by plan 261118-1045)"
status: settled
source:
  - p-rk25cfw4ct
created: 2026-12-24
case: wf-run-1798150928176-9be47a43
---

# Discovery: `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by plan 261118-1045)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The debt the row names no longer exists. landRunnerItem was deleted rather than moved onto the landing use case: 4b667b497c removed src/runner/merge.mjs and the approve, sync-root and merge verbs because `fgos land` covers them. Nothing is left to implement; the row only needs to be closed as resolved by that commit.

## 4. Quyết định đã chốt

**D1**

> Make no code change and do not recreate landRunnerItem or a Node landing path to satisfy the literal wording of 'Done when'.

**D2**

> Treat the intent of 'Done when' (no second landing path, callers moved or removed) as met by the deletion in 4b667b497c.

**D3**

> The single landing use case now lives in packages/land/rust/src/land.rs, not in packages/supervision/rust/src/land.rs as the row says.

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

> test ! -e src/runner/merge.mjs && ! git grep -qE 'landRunnerItem|mergeRunnerItem' -- apps packages scripts test

**Evidence**

> plans/backlog/p-rk25cfw4ct-landrunneritem-src-runner-merge-mjs-870-still.md:18 - Done when: landRunnerItem calls the landing use case and its own path is deleted, every caller moved; status is still proposed (line 4)
> commit 4b667b497c (2026-12-16, ancestor of HEAD b3dd97d6) - deletes src/runner/merge.mjs, approve, sync-root, merge list|next and the Node Land runner; its message says the Node merge cluster has no caller left because `fgos land` asks consent and the Iron Law at the trunk
> docs/platform/git/spec.md:455 - records that landRunnerItem was deleted in 4b667b497c
> packages/land/rust/src/land.rs:343 - pub fn land is the landing use case; line 1432 is its branch path
> git grep for landRunnerItem, mergeRunnerItem, createGitLand and runner/merge.mjs over *.mjs, *.js, *.ts, *.cjs, *.rs and *.json (excluding .fgos, plans, docs) - no code caller; the only hits are old path mentions in an archive report and a citation-drift baseline

Source: p-rk25cfw4ct

discussion: settled
