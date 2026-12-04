---
id: p-blcw4nn6pl
title: fgos worktree remove reports a dirty-worktree refusal as host-output-unreadable instead of worktree-dirty-preserved
status: done
priority: P3
area: git
created: 2026-12-04
createdBy: supervisor:fgos-j36s@fg-server2
---

# Why

On 2026-12-04 the supervisor ran `fgos worktree remove <path> --delivered-to main` on two dirty superseded worktrees of plan 261204-0552-tier-7-domain. The host refused correctly with worktree-dirty-preserved, but the client answered code host-output-unreadable with that code only in the detail, so a caller that branches on `code` reads a protocol fault instead of a normal refusal.

# Done when

`fgos worktree remove --delivered-to main` on a dirty linked worktree answers code worktree-dirty-preserved (exit as a refusal, not a host fault), proved by the owning worktree-remove test.

# Notes

Repro paths: /home/vantt/projects/forgent-worktrees/261204-0552-tier-7-domain-p01 and -p03 (kept, dirty). The code appears in packages/git/rust/src/worktree.rs and apps/fgos/src/wiring/supervision.rs.

Done by plan 261204-0915-tier-9-surface phase 14, landed at cb09b81e75 (2026-12-04). `worktree::refusal_of` now runs the same mapping the land path uses (`supervision::worktree_removal_refusal_code`) over the Git port's message, so a dirty-worktree refusal prints as `worktree-dirty-preserved: <sentence>` and a caller that reads the code from the line finds it instead of `host-output-unreadable`; a refusal with no code keeps its own text, and a held admin lock stays the `lock-timeout` category. Proofs `a_dirty_worktree_refusal_leads_with_worktree_dirty_preserved`, `a_refusal_with_no_code_keeps_its_own_text` and `a_held_admin_lock_stays_the_lock_timeout_category`.
