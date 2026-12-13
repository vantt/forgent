---
id: p-mxpv6beuzs
title: "Bug: `assembleSkills()`/`fgos setup` unconditionally overwrites `.agents/skills/**` from…"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: `assembleSkills()`/`fgos setup` unconditionally overwrites `.agents/skills/**` from `domains/*/skills/**` + `core/skills/**`, with zero dirty-check and zero coordination with `.fgos/main-checkout.lock` — causing repeated, reproducible `fgos approve` stuck-merge-abort cascades on the shared main checkout under concurrent load.

Reproduced live 2026-08-23 landing tsk-2yog (a diff scoped ONLY to `.agents/skills/**`, 5 skill-prose files): `fgos approve tsk-2yog` failed 5 times in a row with the identical error `post-merge verify failed for "fgw/tsk-2yog" and "git merge --abort" itself failed: Command failed: git merge --abort / error: Entry '.agents/skills/fgos-coding-driving/references/loop-mechanics.md' not uptodate. Cannot merge. / fatal: Could not reset index file to revision 'HEAD'.`

Root cause chain, confirmed by direct forensics (blob-hash-level comparison, live polling of file content during a run, and reading `src/setup/skill-wrappers.mjs` directly) — same underlying mechanism tsk-5hz already tracks (assembleSkills silently reverting `.agents/skills/**` hand-edits), but via a DIFFERENT, newly-confirmed trigger path: a concurrent session's live `fgos setup` invocation racing another session's in-flight `fgos approve` merge/verify, not tsk-5hz's own npm test/doctor-fresh-run.test.mjs side-effect trigger.

1. `assembleSkills` (src/setup/skill-wrappers.mjs:183), called via `materializeSkillsIntoProject`/the `fgos setup` verb (bin/fgos.mjs:3749), unconditionally copies `core/skills/**`+`domains/[domain]/skills/**` INTO `.agents/skills/**` — no dirty-check, no `.fgos/main-checkout.lock` coordination.
2. tsk-2yog's own diff edited only `.agents/skills/**` (5 files) directly, never the real `domains/coding/skills/**` source `assembleSkills` derives them from. Confirmed live: `.claude/skills/`, `domains/coding/skills/`, `plugins/fgOS/skills/` still hold the pre-tsk-2yog blob even after tsk-2yog was delivered.
3. Consequence: any concurrent `fgos setup` call during another session's live `fgos approve` verify window silently reverts `.agents/skills/**` mid-flight — observed via 3-second polling: file hash flips back to the exact pre-merge blob ~60s into a ~110s verify run. This corrupts the in-progress merge's working tree so `runGoalCheck`'s grep-based checks read stale content, causing a false verify failure, then `abortMergeIfPossible` (src/runner/merge.mjs:1129) also fails because the working tree no longer matches git's internal merge state (not uptodate, cannot merge), leaving MERGE_HEAD stuck (exit 9, no JSON envelope) — the exact failure class tsk-40a named (git merge --abort can itself fail).

Confirmed NOT a flake in tsk-2yog's own content: manually re-staged the identical merge and ran the item's own full verify command directly — passed cleanly (3774/3774 tests) every time checked immediately after merging, before the ~60s corruption window. Recovery required 5 full approve attempts before a fast manual git merge --no-commit followed by git commit --no-edit (completing in seconds, ahead of the corruption window) let a retry land cleanly via the idempotent already-merged path.

Separate contributing factor observed same session: one fgos approve attempt also failed with a runner config error naming capabilities.impact-analysis prefer gitnexus but no such executor registered — .fgos/config.json's runner.executors list was transiently empty when read, back to its normal 6-entry state seconds later, indicating .fgos/config.json is ALSO concurrently mutated by other sessions without adequate atomicity during a long-running verify. Possibly the same class of problem as this item, possibly distinct — worth scoping together at discovery.

Depends on tsk-5hz (already tracks the core assembleSkills root cause via its own, different trigger). Fix direction to weigh alongside tsk-5hz's own candidates: assembleSkills's write path should acquire .fgos/main-checkout.lock (or refuse/wait) before overwriting .agents/skills/**, the same way approve/sync-root's own git work is now guarded post-tsk-2qp. Related: tsk-40a (the git-merge-abort-cascade downstream symptom this exposes), tsk-2qp (approve's lock now guards merge/commit, but not fgos setup's separate write path), tsk-5sr (a separate, likely-related instance of concurrent .fgos/config.json mutation causing a stuck item).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-21p
old status: todo
kind: bug
deps: tsk-5hz
refs: none
