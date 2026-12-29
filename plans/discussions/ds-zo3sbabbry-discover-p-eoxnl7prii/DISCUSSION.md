---
id: ds-zo3sbabbry
title: "Discovery: Split infra work out of the merge, state and events verbs so host-surface files rank honestly"
status: settled
source:
  - p-eoxnl7prii
created: 2026-12-24
case: wf-run-1798152266492-c592cab6
---

# Discovery: Split infra work out of the merge, state and events verbs so host-surface files rank honestly

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The intent is understood and the work is already overtaken. All 14 named .mjs files were deleted on 2026-12-15 and 2026-12-16, the host-surface component now covers only apps/fgos/ and apps/fgctl/ at hexagon entry with an empty exceptions list, and the owner answer the item cites (q-rvwbfgqkyh A) was replaced on 2026-12-07. No code change is expected. What remains is to run the verify command and close the row through a thin plan that cites it. The zero-violation half of Done-when was not re-run here; plan 261218-0042-authority-violations-to-zero is marked done with that as its first criterion, which does not prove the state at today's HEAD.

## 4. Quyết định đã chốt

**D1**

> docs/platform/component-authority/spec.md, decision of 2026-12-07 (q-ibpo55wijp A): replaces q-rvwbfgqkyh (A); previously held files now carry their true values

**D2**

> q-s74xar5r3e (A, 2026-12-18): a crate root that only declares modules takes its modules' shared value, else entry

## Hand-off

**Outcome (the item as written)**

> Split infra work out of the merge, state and events verbs so host-surface files rank honestly
> 
> 
> # Why
> 
> host-surface keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).
> 
> # Done when
> 
> src/cli/verb-exit.mjs, src/verbs/events/context.mjs, src/verbs/merge/{approve,catchup,iron-law-level,merge,promote-to-component,reject,review,sync-root}.mjs and src/verbs/state/{edit,move,read,step}.mjs carry their true hexagon value with no held exception, and the hexagon report shows no violation in host-surface paths.
> 
> # Notes
> 
> Files listed under host-surface in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

**Verify command**

> test -z "$(git ls-files src/cli/verb-exit.mjs src/verbs)" && fgos coding authority check --all

**Evidence**

> packages/component-authority/model/components.yaml:80 - host-surface is hexagon entry, paths apps/fgos/ and apps/fgctl/, exceptions []
> commit 8b8c023a49 (2026-12-16) - deleted src/cli/verb-exit.mjs; c59e306753 (2026-12-16) deleted src/verbs/events/context.mjs
> commits 4b667b497c (2026-12-16) and bc25b57334 (2026-12-15) - deleted the eight named src/verbs/merge/*.mjs files
> commits ff458fddbb, 0cc9002e66 and 471aa547aa (2026-12-16) - deleted src/verbs/state/{read,edit,move,step}.mjs
> docs/platform/component-authority/spec.md:385 - the 2026-12-07 decision replaced q-rvwbfgqkyh (A) and gave held files their true values
> plans/261218-0042-authority-violations-to-zero/plan.md:4 - status done; its acceptance criterion 1 is authority check --all with 0 violations

Source: p-eoxnl7prii

discussion: settled
