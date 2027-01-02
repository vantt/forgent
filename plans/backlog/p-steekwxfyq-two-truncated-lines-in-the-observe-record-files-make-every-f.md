---
id: p-steekwxfyq
title: "Two truncated lines in the observe record files make every fgos call print an observe records: skipped warning"
status: proposed
area: observe
workType: bug
created: 2027-01-02
createdBy: agent:claude-33tl@fg-server
---

# Why

Every fgos call in this checkout prints 'fgos: warning: observe records: skipped .fgos/observe/records/day-2026-12-27.jsonl:2229: EOF while parsing a string at line 1 column 229' and 'skipped .fgos/observe/records/day-2026-12-30.jsonl:228: EOF while parsing a string at line 1 column 60'. Verified by reading the files on 2027-01-02: line 2229 of day-2026-12-27.jsonl (3344 lines) is 230 bytes and line 228 of day-2026-12-30.jsonl (3557 lines) is 61 bytes, both cut off in the middle of a record of kind fgos.watcher.tick, and neither is the last line, so later writers kept appending after a cut write. The warning also lands in hook output and in the output of land, merge and backlog add in the chat.

# Done when

The writer of the observe records cannot leave a partial line (or a reader names the cause once and repairs or quarantines it), the two existing lines are dealt with, and a test owns the no-partial-line behaviour.

# Notes

Cause of the cut writes is not established (no process was traced); the two files are untracked run data, not edited here. First seen in transcript 62446e89 from 2026-12-28, the 12-30 line from 2026-12-30.
