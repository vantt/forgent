---
id: p-pabnpvvakr
title: Backlog checkpoint refuses every render when a row still pending on this machine was already archived by another machine's checkpoint
status: done
statusC: done
area: work-item
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-itgh@fg-server2
---

# Why

On fg-server2 on 2026-12-22 (main level with origin) `fgos backlog checkpoint` refused checkpoint-row-invalid with duplicate-id for p-f6wtmvgxez, p-doniwoyqn7, p-o2fecug62k, p-a34vwxpjom and p-4eaehl47am, so no fact written on this machine can be rendered or landed. Each row is closed and its file is in plans/backlog-archive, but .fgos/runtime/pending-files here still holds an entry at its old plans/backlog path. In apps/fgos/src/wiring/backlog_checkpoint.rs the load finds the row through its archive file and answers only that path; the commit step then adds every pending file whose path the load did not answer, so the row is written at both paths and the index refuses the id as used twice.

# Done when

A pending file whose row the checkout already holds at another path (open or archive) is dropped from the commit and cleared from the pending store when the checkpoint settles. One test covers a stale pending file for an archived row, and still renders a pending row that no checkout file holds. `fgos backlog checkpoint` on fg-server2 lands with the five rows above left once each, in the archive.

# Notes

Related but different cause: p-xq3shspjlt (a plan cites a row whose file never landed). The archive files of p-f6wtmvgxez and p-o2fecug62k on fg-server2 are untracked, and p-4eaehl47am also has an untracked open copy; do not delete them by hand before the fix has read them. Found by the supervisor wake of 2026-12-22 11:14.
