---
id: p-55l62dksis
title: "The Git ledger archive keeps one file per entry for ever: store each archive pass as one file and delete it after 90 days"
status: proposed
area: git
workType: task
dependsOn:
  - p-djw435fsb4
discoveredFrom: p-djw435fsb4
created: 2026-12-24
createdBy: planner:fgos-gfup@fg-server
---

# Why

Housekeeping moves old ledger entries of the Git journal into compacted-archive/entries, one file each, and nothing ever deletes them. An entry is at most 512 bytes but takes about 4 KB on disk (the ledger measured 126,522 entries in 506 MB on 2026-12-13). At about 5,000 receipts a day that is about 20 MB a day without an end. On fg-server the passes of 2026-12-22 alone archived 157,168 entries. Each pass also writes a move record that lists the same ids again.

# Done when

One archive pass writes one file that holds the moved entries unchanged and replaces both the entry files and the move record. The file is durable before any source entry is removed, so an interrupted pass loses nothing and the next pass finishes it. An archive file older than 90 days is deleted by the same housekeeping, within its bound. `fgos git compact --restore-archive` still brings back every entry still held, with the same rules for an id that is in use again. The existing entries/ and moves/ directories are converted or aged out in bounded passes, and the old path is deleted from the code. The Git spec states the format and the 90 days.

# Notes

The owner chose this shape in chat on 2026-12-24: one file per pass, deleted after 90 days. Rejected then: keeping the files for ever, and deleting expired entries with no archive. The 90 days is a proposal the owner accepted, not a measured need. It adds a deletion where the decisions of 2026-12-11 and 2026-12-13 say entries are moved, never deleted, so the spec's section 20 needs a new entry. Do it after plan 261224-0811-git-ledger-archived-by-age, which decides when a pass runs and changes the same functions. Code: archive_old_ledger, restore_ledger_archive and move_ledger_entries in packages/git/rust/src/wal.rs. A search of origin/main on 2026-12-24 found no reader of the archive but the restore. The planner decides how an entry's age survives a restore (today the hard link keeps the file time). Estimated size: at most 2.5 MB a day, about 225 MB at 90 days.
