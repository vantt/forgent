---
id: p-2sckfs43kh
title: A land that conflicts on a hand-written Rust file keeps main's whole file and drops the branch's edits without refusing
status: done
statusC: done
priority: P0
area: supervision
workType: task
created: 2026-12-13
createdBy: agent:claude-xuge@fg-server
---

# Why

The land door counts every apps/**/*.rs, packages/**/*.rs and test/**/*.rs path as regenerated (.fgos/config.yaml regenerate.files, added 2026-12-08 so the land can run cargo fmt). For a conflicted path that matches, packages/supervision/rust/src/land.rs:2479-2499 does not refuse with land-conflict-aborted: it takes the target's blob for the file (base_files gets self.blob_at(target, path)) and regeneration only runs cargo fmt. A branch whose .rs edit conflicts with a newer main loses all of its edits to that file, and the land reports success. Found by the close red team of plan 261114-2051 (failure-mode review, 2026-12-13); main takes many commits a week on land.rs, wiring/supervision.rs and wiring/session_write_publish.rs, so such conflicts are frequent.

# Done when

A content conflict in a hand-written Rust file refuses the land (land-conflict-aborted, naming the file) or is resolved by a real merge, never by taking the target's bytes; only files a generator writes whole are settled by regeneration; a land test proves a conflicting .rs edit is not dropped.

# Notes

Evidence: packages/supervision/rust/src/land.rs:2479-2499; .fgos/config.yaml regenerate.files (the three .rs globs and their @fgos:why owner decision 2026-12-08 Q2 option A). The rs globs were added for formatting, not for conflict settlement.

Planner input, 2026-12-16: the owner approved a full plan for this row (P0). The plan includes an audit of every land since 2026-12-08 for branch edits to `.rs` files that were silently dropped, with its findings reported to the secretary.
