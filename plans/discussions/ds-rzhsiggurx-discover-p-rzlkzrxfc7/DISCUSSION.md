---
id: ds-rzhsiggurx
title: "Discovery: A refused backlog add leaves no accepted event behind"
status: settled
source:
  - p-rzlkzrxfc7
created: 2026-12-24
case: wf-run-1798147215886-2de8c81e
---

# Discovery: A refused backlog add leaves no accepted event behind

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Confirmed by reading the source (not reproduced): in Door::add a successful append followed by a failed self.view() takes the same branch as a failed append, so the pending file is cleared while the created event stands, and the clear's own error is dropped. The change can be planned by separating three outcomes: append failed (clear); read-back says the key lost the race (clear); read-back could not be made (keep the pending file). A failed clear is reported in the returned refusal.

## 4. Quyết định đã chốt

**D1**

> When the read after the append fails, keep the pending file so the next checkpoint renders it; the item allows this, and backlog_checkpoint.rs:840-852 already writes a pending file's own bytes.

**D2**

> The answer in that case must not read as a plain refusal of the row: it names the row id and says the row file is pending and must not be added again. Answering the row as recorded without a successful read-back would claim an acceptance that was not confirmed.

**D3**

> A failed clear is attached to the returned refusal as a detail; the original refusal code stays.

**D4**

> The add contract text and docs/platform/supervision/spec.md section 4.3 are updated to match.

## Hand-off

**Outcome (the item as written)**

> A refused backlog add leaves no accepted event behind
> 
> 
> # Why
> 
> `fgos backlog add` appends the row's created event and then reads the stream again to see whether it was accepted (apps/fgos/src/wiring/backlog_door.rs, the add function). When that second read fails, the call is refused and the pending file is cleared, but the appended event stays. The result is an item with no row file, and a caller that retries gets a second item for the same work. The error of the clear itself is also discarded (`let _ = self.pending.clear(..)`).
> 
> # Done when
> 
> When the read after the append fails, the caller is not told that the row was refused while its event stands: the door either answers the recorded row or keeps the pending file so the next portfolio land renders it. A failed clear is reported. A test makes the second read fail and proves that no item is left without its file.
> 
> # Notes
> 
> Found by the review of plan 261216-1503-rows-duplicate-threshold-measured-with-advice, by reading the source; not reproduced. The behaviour is older than that plan, which only corrected the sentence in docs/platform/supervision/spec.md section 4.3.

**Verify command**

> cargo test -p fgos --test all -- backlog_door backlog_add

**Evidence**

> apps/fgos/src/wiring/backlog_door.rs:426-428 - the pending file is recorded before the append
> apps/fgos/src/wiring/backlog_door.rs:430-437 - append and read-back are chained into one result
> apps/fgos/src/wiring/backlog_door.rs:438-441 - any error clears the pending file with `let _ =` and returns the refusal
> apps/fgos/src/wiring/backlog_door.rs:443-448 - a failed facts write already names the recorded row id in its refusal
> apps/fgos/src/wiring/backlog_host.rs:574 - add is called with WriteOpts::default(), so a caller retry carries no replay key
> apps/fgos/src/wiring/backlog_checkpoint.rs:840-852 - pending files the load did not answer are written with their own bytes
> apps/fgos/tests/backlog_door.rs:704-727 - FailingLog fails only append; it can be extended to fail a read after an append
> packages/supervision/rust/src/pending.rs:323-342 - clear returns Result<(), String>
> docs/platform/supervision/spec.md:258 - states that the door tries to clear the pending file and an appended event is not removed

Source: p-rzlkzrxfc7

discussion: settled
