---
id: ds-hd73i3lyvu
title: "Discovery: A backlog row written by `fgos backlog add` never reaches main: the pending-files queue has no path into a land"
status: settled
source:
  - p-sdob6gbxdj
created: 2026-12-24
case: wf-run-1798146902021-f3e94944
---

# Discovery: A backlog row written by `fgos backlog add` never reaches main: the pending-files queue has no path into a land

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered. `fgos backlog checkpoint` carries each pending row file, lands it through the land door (land_paths_held) and clears the queue after publish. Git blame dates that code to 2026-12-16, after the 2026-12-11 observation in the row. `fgos land --paths` still does not read the queue, but the row's goal does not require it. The backlog add contract text names checkpoint and matches the code. What remains is to run the proof and close the row.

## 4. Quyết định đã chốt

**D1**

> Do not add a second carrier or make `fgos land` read the queue: checkpoint is the one path and it already goes through the land door.

**D2**

> No code, test or help-text change is needed; the footprint lists the files that already own the behaviour, for reference.

**D3**

> Closing the row still follows the work-item door (a done plan that cites it).

## Hand-off

**Outcome (the item as written)**

> A backlog row written by `fgos backlog add` never reaches main: the pending-files queue has no path into a land
> 
> 
> # Why
> 
> `fgos backlog add` records an event and writes a pending file under .fgos/runtime/pending-files/ (git-ignored), and its help says a later land carries the file. Nothing does. PendingFileStore (packages/supervision/rust/src/pending.rs) has writers (apps/fgos/src/wiring/backlog_door.rs, backlog_host.rs) and one reader (apps/fgos/src/wiring/portfolio.rs, tracked_rows); no code puts a pending file into a commit. `fgos land --paths <file>` and `--paths plans/backlog.md` both answer land-paths-empty. PendingFileStore::clear is never called, so two entries stayed in the queue even after a manual land. Observed 2026-12-11: two rows (p-uykdzhkrp5, p-flcz3o5pwo) only reached main by building the row files by hand from the `bytes` field of the pending JSON, committing them on a branch and landing it (commit 2548687e9a).
> 
> # Done when
> 
> A row made by `fgos backlog add` reaches main through the existing land door with no hand-built file: the land carries the pending file when the path is under plans/backlog/ and clears the queue entry after publish, or `backlog add` goes through the land door itself. One owning test proves add -> land -> row file on main and an empty queue; the help text of `backlog add` is true.
> 
> # Notes
> 
> L10: extend the land door (the pending reader already lives in portfolio.rs), do not add a second carrier. Trade-off of the recommended fix (land reads and clears the queue): one path and no extra commit, but land must now treat the queue as input and clear it only after a successful publish. The alternative (backlog add commits through the land door) is simpler to reason about but makes every add pay a land (20-35 minutes when Rust is touched) and one more commit on main per row, against the writes-to-main rule. plans/backlog.md is generated; never edit it by hand.

**Verify command**

> cargo test -p fgos --test all -- backlog_add_then_a_checkpoint a_pending_row_the_checkout_already_archived

**Evidence**

> apps/fgos/src/wiring/backlog_checkpoint.rs:768 - checkpoint reads the pending files, and lines 844-859 write their rows into the files to commit
> apps/fgos/src/wiring/backlog_checkpoint.rs:986 - the written paths are landed through land_paths_held
> apps/fgos/src/wiring/backlog_checkpoint.rs:3202 - settle calls pending.clear for the files the land carried
> apps/fgos/src/wiring/backlog_checkpoint.rs:962 - git blame dates land_and_settle to commit 17f43a2d59a, 2026-12-16
> apps/fgos/tests/backlog_checkpoint.rs:2556 - test: add then checkpoint puts the row file and its index line on the target branch
> apps/fgos/tests/backlog_checkpoint.rs:2720 - the test starting at line 2662 asserts the queue is empty after the checkpoint, with a freshly added row (line 2680) on the branch (line 2705)
> packages/work-item/contracts/backlog-door.v1.json:11 - add says the row waits until the next `fgos backlog checkpoint` lands the pending file
> .fgos/runtime/pending-files/ - listed empty in the main checkout during this run

Source: p-sdob6gbxdj

discussion: settled
