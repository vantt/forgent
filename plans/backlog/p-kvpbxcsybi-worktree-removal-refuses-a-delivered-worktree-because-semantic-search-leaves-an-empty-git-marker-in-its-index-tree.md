---
id: p-kvpbxcsybi
title: Worktree removal refuses a delivered worktree because semantic search leaves an empty .git marker in its index tree
status: proposed
area: git
workType: bug
created: 2026-12-30
createdBy: supervisor:fgos-ez3k@fg-server
---

# Why

On 2026-12-30 `fgos worktree remove --discard-ignored` refused a delivered worktree of plan 261127-1003-h2-step2-core-write-door with worktree-ignored-repository-preserved. The nested repository it named is .fgos/runtime/search-spaces/authority/tree/.git: an empty directory in the semantic-search index, beside one generated components.yaml. The index is a rebuildable view, but the ignored-bytes count in packages/git/rust/src/worktree.rs refuses any .git entry. Any worktree where the authority space was built is therefore kept until a person moves the folder by hand from outside a sandbox.

# Done when

A delivered, clean worktree whose only .git entry is the one fgOS itself makes under .fgos/runtime/search-spaces is removed by `fgos worktree remove --delivered-to main --discard-ignored` with no hand step, and a worktree holding a real nested repository is still refused.

# Notes

Seen in p10 and p14 of that plan on fg-server; p14 reached this refusal, p10 is stopped earlier by worktree-worker-state-preserved. The marker's creator was not traced in code. The refusal also names no path, so finding it took a scan.
