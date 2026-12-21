---
id: p-rzlkzrxfc7
title: A refused backlog add leaves no accepted event behind
status: proposed
priority: P3
area: work-item
workType: task
discoveredFrom: p-ruv3qjcgpj
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-2doi@fg-server2
---

# Why

`fgos backlog add` appends the row's created event and then reads the stream again to see whether it was accepted (apps/fgos/src/wiring/backlog_door.rs, the add function). When that second read fails, the call is refused and the pending file is cleared, but the appended event stays. The result is an item with no row file, and a caller that retries gets a second item for the same work. The error of the clear itself is also discarded (`let _ = self.pending.clear(..)`).

# Done when

When the read after the append fails, the caller is not told that the row was refused while its event stands: the door either answers the recorded row or keeps the pending file so the next portfolio land renders it. A failed clear is reported. A test makes the second read fail and proves that no item is left without its file.

# Notes

Found by the review of plan 261216-1503-rows-duplicate-threshold-measured-with-advice, by reading the source; not reproduced. The behaviour is older than that plan, which only corrected the sentence in docs/platform/supervision/spec.md section 4.3.
