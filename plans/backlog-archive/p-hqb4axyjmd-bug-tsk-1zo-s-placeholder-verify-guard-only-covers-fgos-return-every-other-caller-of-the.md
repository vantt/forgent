---
id: p-hqb4axyjmd
title: "Bug: tsk-1zo's placeholder-verify guard only covers `fgos return` -- every other caller of the…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: tsk-1zo's placeholder-verify guard only covers `fgos return` -- every other caller of the shared goal-check path (runGoalCheck/runCommand, src/runner/goal-check.mjs) still shells out to a literal placeholder verify with no guard, producing a raw shell error instead of a clean refusal.

Directly reproduced this session: fgos sync-root tsk-1fp (a root item whose verify is still FALLBACK_VERIFY, "chưa xác định — bổ sung thủ công") returned {"outcome":"blocked","reason":"verify-fail","exitStatus":127,"output":"/bin/sh: 1: chưa: not found"} -- the exact same failure class tsk-1zo fixed for return, but through a completely different call path: sync-root -> syncRootUseCase (src/verbs/merge/sync-root.mjs) -> mergeRunnerItem (src/runner/merge.mjs) -> runGoalCheck/runCommand (src/runner/goal-check.mjs), none of which import or check hasRealVerify. Item state was unaffected (status stayed doing, per sync-root's own contract), so this is not data-corrupting, but it is the same confusing UX bug tsk-1zo was submitted to close.

Why tsk-1zo's own fix doesn't cover this: it deliberately added the guard only inline in bin/fgos.mjs's case 'return' (both branch-source and main-source paths), reasoned there (docs/history/tsk-1zo-return-verify-placeholder-guard/plan.md) that guarding the shared runGoalCheck primitive itself was out of scope because GitNexus impact analysis showed HIGH risk / 8 callers (startupReap, dispatchClaimedItem, runWatch in src/runner/loop.mjs; retargetMember in src/runner/promote-engine.mjs; plus src/verbs/merge/approve.mjs and src/runner/merge.mjs's own direct calls) and runGoalCheck's own documented contract is that it NEVER rejects -- every caller assumes a resolved {passed,status,timedOut,output}. That reasoning was correct for return specifically (an item can only reach approve/merge by first passing return's own gate) but missed that sync-root operates on ROOT items that are NOT going through return at all -- a root with still-open children (like tsk-1fp, tsk-17h) gets synced via sync-root while status is still doing/todo, well before any return call, so return's guard never applies to it.

Fix direction (does not require breaking runGoalCheck's never-reject contract): add the placeholder check INSIDE runGoalCheck (or runCommand) itself as an early, non-throwing branch -- when hasRealVerify(item.verify) (or the raw command string) fails the check, resolve the SAME {passed:false, status:null, timedOut:false, output:'<clear placeholder message>'} shape every other failure branch already resolves (mirrors the existing spawn-error branch's shape exactly, src/runner/goal-check.mjs:82-86) instead of ever calling spawn. This still never rejects (satisfies every one of the 8 callers' existing assumptions unchanged), but replaces the raw /bin/sh: 1: <word>: not found text with something a person or a downstream errorClass classifier could actually read as "the verify was never set" rather than a generic verify-miss. return's own dedicated pre-flight guard (tsk-1zo) can stay as-is -- it gives a strictly better UX for that one caller (a hard StoreError('validation') refusal, exit 4, item never even moves to blocked) -- this item is about closing the gap for every OTHER caller that has no equivalent pre-flight check of its own (sync-root confirmed; approve/catchup/promote-to-component/the async runner not directly reproduced this session but share the identical unguarded runGoalCheck call, so likely affected too -- worth a quick check when this item is worked, not assumed).

Out of scope for this bug: fixing tsk-1fp/tsk-17h's own actual placeholder verify values -- those are separate, expected states for in-progress items with open children (tsk-1fp's 6 children and tsk-17h's 2 children are all still todo; their own verify commands will get set for real once their own planning stages assign one), not itself a defect.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-60i
old status: todo
kind: bug
deps: none
refs: none
