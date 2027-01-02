---
id: p-cqhnaysxbk
title: "`fgos search-space status` in a linked worktree reads the worktree's own absent index and is refused outright when the worktree has no .fgos/, while `fgos doc locate` reads the main checkout's index"
status: proposed
area: semantic-search
workType: task
created: 2026-12-29
createdBy: agent:claude-33tl@fg-server
---

# Why

Found on 2026-12-29 while fixing p-n3vhv4psyw. From a linked worktree `fgos search-space status --space doc-locate` printed 'index absent: 0 of 0 chunks' while the main checkout says 'ready 43043 of 43043'. apps/fgos/src/wiring/search_space.rs index_home (about line 255) sets project_root to the caller's root and answer_status (about line 320) passes it on, whereas apps/fgos/src/wiring/doc_locate.rs (about line 203) resolves fgos_git::main_checkout_root. The route has store require, so a worktree with no .fgos/ is refused before the verb runs. Phase 9 of plan 261127-1003-h2-step2-core-write-door says a linked worktree reads main's index, so the one verb that shows the index state should agree with the verb that uses it.

# Done when

From a linked worktree with and without .fgos/, `fgos search-space status` reports the state of the index that `fgos doc locate` reads there (the main checkout's), one test at the lowest layer owns it, and the semantic-search spec says which index a worktree sees.

# Notes

Decide with the semantic-search owner whether status (and repair) belong to the main checkout only, and whether the route takes the storeless declaration added by the fix to p-n3vhv4psyw.
