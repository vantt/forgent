---
id: p-sdob6gbxdj
title: "A backlog row written by `fgos backlog add` never reaches main: the pending-files queue has no path into a land"
status: proposed
priority: P2
area: supervision
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-b3fr@fg-server
---

# Why

`fgos backlog add` records an event and writes a pending file under .fgos/runtime/pending-files/ (git-ignored), and its help says a later land carries the file. Nothing does. PendingFileStore (packages/supervision/rust/src/pending.rs) has writers (apps/fgos/src/wiring/backlog_door.rs, backlog_host.rs) and one reader (apps/fgos/src/wiring/portfolio.rs, tracked_rows); no code puts a pending file into a commit. `fgos land --paths <file>` and `--paths plans/backlog.md` both answer land-paths-empty. PendingFileStore::clear is never called, so two entries stayed in the queue even after a manual land. Observed 2026-12-11: two rows (p-uykdzhkrp5, p-flcz3o5pwo) only reached main by building the row files by hand from the `bytes` field of the pending JSON, committing them on a branch and landing it (commit 2548687e9a).

# Done when

A row made by `fgos backlog add` reaches main through the existing land door with no hand-built file: the land carries the pending file when the path is under plans/backlog/ and clears the queue entry after publish, or `backlog add` goes through the land door itself. One owning test proves add -> land -> row file on main and an empty queue; the help text of `backlog add` is true.

# Notes

L10: extend the land door (the pending reader already lives in portfolio.rs), do not add a second carrier. Trade-off of the recommended fix (land reads and clears the queue): one path and no extra commit, but land must now treat the queue as input and clear it only after a successful publish. The alternative (backlog add commits through the land door) is simpler to reason about but makes every add pay a land (20-35 minutes when Rust is touched) and one more commit on main per row, against the writes-to-main rule. plans/backlog.md is generated; never edit it by hand.
