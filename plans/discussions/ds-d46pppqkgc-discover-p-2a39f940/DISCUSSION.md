---
id: ds-d46pppqkgc
title: "Discovery: Neither fgOS trigger path (interactive pick, headless runner) reaches an MVP2-equivalent outcome on"
status: open
source:
  - p-2a39f940
created: 2026-12-25
case: wf-run-1798164670228-6762e92e
---

# Discovery: Neither fgOS trigger path (interactive pick, headless runner) reaches an MVP2-equivalent outcome on

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row asks to fix `fgos return` and `fgos-runner --once` and to re-run two live cases. Those verbs and the runner were deleted on 2026-12-15 and not ported, so the fix scope and the done condition cannot be carried out as written.

**Open: the missing point**

> Disposition of the row: retire it as superseded by D-ADR0093 (decision 78 is delete Work), letting goal p-n536gu4to3 carry the end-to-end outcome (recommended), or rewrite it as an interactive and headless end-to-end proof on the current doors (fgos backlog claim, fgos run, fgos workflow start, fgos land), with a new done condition.

**Evidence**

> docs/platform/runner/spec.md:60 - fgos-runner, its loop and the verbs take, pick, return and unclaim were deleted on 2026-12-15, ported to nothing
> docs/platform/work-state/spec.md:1399 - D-ADR0093 deletes the Work store and its verbs; replacement doors include fgos backlog, fgos workflow, fgos land and fgos worktree
> plans/backlog/p-2a39f940-neither-fgos-trigger-path-interactive-pick.md:18 - the fix scope targets bin/fgos.mjs and fgos-runner.mjs and requires re-running the two old live cases; bin/ and docs/history/mvp2-scope-test-infra/ are absent from the checkout
> plans/261222-1322-fast-p-5ofiiuacok/reports/lead-261222-1324-work-verbs-deleted-not-ported.md:8 - a similar row was closed on the evidence that its verbs had been deleted
> plans/backlog/p-n536gu4to3-a-project-other-than-fgos-installs-configures-and-runs-on-fgos-end-to-end.md:21 - the row's goal asks that a second real project complete install through a landed change

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Neither fgOS trigger path (interactive pick, headless runner) reaches an MVP2-equivalent outcome on
> 
> 
> # Why
> 
> Neither fgOS trigger path (interactive pick, headless runner) reaches an MVP2-equivalent outcome on its own terms — different failure shapes, not equivalent
> 
> # Done when
> 
> Case 1 (interactive /fgOS:pick, tsk-57u, docs/history/mvp2-scope-test-infra/reports/case-1-interactive.md) reaches all three literal artifacts -- green verify (23 pass/0 fail), a real commit (4f501f1) on the item's own fgw/tsk-57u branch, and a clean worktree teardown -- but fgos return's fresh-claim path measures only the ORIGINAL checkout's HEAD, never the fgw/<id> branch pick itself created, so return structurally refuses to register the completed work and the item is stuck at awaiting-human instead of proposed/done. Case 2 (headless fgos-runner --once, docs/history/mvp2-scope-test-infra/reports/case-2-headless.md) never reaches ANY of the three artifacts: fgos-runner.mjs resolves repoRoot via git rev-parse --show-toplevel with no override flag/env, dogfood-fixture is not its own git repo, so a real --once invocation would claim and dispatch real forgent work off the live repo/.fgos/state.json (8 real items) -- confirmed unsafe twice, never invoked for real. Fix scope: (a) fgos return's branch-aware path (bin/fgos.mjs:1306) must also accept a first, ordinary interactive pick's fgw/<id> branch, not only a re-claimed already-blocked item's branchHeadAtTake; (b) fgos-runner needs a cwd-rooted root override (e.g. --root/FGOS_ROOT) parallel to the fgos.mjs verbs' existing process.cwd()-derived isolation, so the headless trigger can be pointed at a testbed instead of always resolving through git toplevel. Done when both cases can independently reach green verify + commit on own branch + clean teardown AND the engine registers completion (proposed/done), proven by re-running this feature's two live cases.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Disposition of the row: retire it as superseded by D-ADR0093 (decision 78 is delete Work), letting goal p-n536gu4to3 carry the end-to-end outcome (recommended), or rewrite it as an interactive and headless end-to-end proof on the current doors (fgos backlog claim, fgos run, fgos workflow start, fgos land), with a new done condition.

Source: p-2a39f940
