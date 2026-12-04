---
id: p-blcw4nn6pl
title: fgos worktree remove reports a dirty-worktree refusal as host-output-unreadable instead of worktree-dirty-preserved
status: proposed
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
