---
id: p-bf524ylx3o
title: Eight src/git Node modules copy the hot-lock exec refusal instead of the holder-lock crate rule
status: done
priority: P3
area: holder-lock
created: 2026-12-02
createdBy: lead:fgos-qt77@fg-server2
---

# Why

src/git/{sync,remote,recovery,scoped-commit,land,restore,worktree,inspect}.mjs each re-implement hotLockDepth() > 0 -> exec-under-hot-lock with their own messages, and four of them throw no code at all. Plan 261202-1059 phase 4 moved the rule into packages/holder-lock/rust/src/hot_record.rs behind holderLock.hotExecRefusal; these copies were outside its footprint (review of that phase, 2026-12-03).

# Done when

rg -n 'hotLockDepth\(\) > 0' src/git returns nothing; each of the eight modules refuses through the holderLock exec refusal (one code, one message source); the hot-lock contract test still passes.

# Notes

Found by the code review of 261202-1059 phase 4. The Node payload is shrinking (legacy-node); if these modules retire with it first, close this row with that commit.

2026-12-04, plan 261203-1922: all eleven src/git modules (config.mjs included) refuse through failIfInside in src/holder-lock/hot-guard.mjs; one wiring proof in test/git/inspect.test.mjs (b71a01f26f).
