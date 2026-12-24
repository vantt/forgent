---
id: ds-gc6p5pnki6
title: "Discovery: event-store p02_review maintenance-beside-writer test hangs the binary when its 5 s timeout fires under load"
status: settled
source:
  - p-htafr6t4nz
created: 2026-12-24
case: wf-run-1798101650666-62ebcfae
---

# Discovery: event-store p02_review maintenance-beside-writer test hangs the binary when its 5 s timeout fires under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The hang comes from ready.recv_timeout(5s).unwrap() at p02_review.rs:275 panicking inside thread::scope while the resume Sender (declared outside the scope) is never dropped or signalled, so the paused writer blocks on recv and the scope never finishes joining it. The later 5 s wait at line 282 already resumes the writer before unwrapping.

## 4. Quyết định đã chốt

**D1**

> Fix only the test: make the scope closure own the resume sender (for example `let resume = resume;` as its first statement), so any panic inside the closure drops it, the writer's recv returns an error and the thread ends; this covers every panic path, not only the reported timeout.

**D2**

> No change to event-store production code.

**D3**

> Done means the test fails fast instead of hanging; raising or removing the 5 s timeout is not asked for.

## Hand-off

**Outcome (the item as written)**

> event-store p02_review maintenance-beside-writer test hangs the binary when its 5 s timeout fires under load
> 
> 
> # Why
> 
> packages/event-store test p02_review::maintenance_reads_beside_a_writer_mid_header... panics on a 5 s timeout under load while the paused writer still waits to be resumed, so the test binary never exits (ran over 20 minutes, had to be killed). A hang is worse than a red: it stalls the whole gate.
> 
> # Done when
> 
> A timeout in that test always releases the paused writer and the test fails fast; the module passes alone and never hangs under load.
> 
> # Notes
> 
> Found in plan:261216-2346-work-item-leftovers-after-harden phase 1 (p-razedv4um5); friction test-flake-under-load.

**Verify command**

> cargo test -p fgos-event-store --test all p02_review::

**Evidence**

> packages/event-store/rust/tests/p02_review.rs:252 - the resume sender is created outside thread::scope (scope starts at line 254), so unwinding the scope closure does not drop it
> packages/event-store/rust/tests/p02_review.rs:245 - the paused writer blocks on self.resume.recv() with no timeout
> packages/event-store/rust/tests/p02_review.rs:275 - ready.recv_timeout(5s).unwrap() panics before resume.send at line 283 can run
> packages/event-store/rust/tests/p02_review.rs:282-285 - the second timeout result is held, the writer is resumed and joined, and only then unwrapped
> packages/event-store/rust/tests/all.rs:37-38 - p02_review is a module of the `all` test binary (packages/event-store/rust/Cargo.toml:51-53), so its hang stalls that whole binary

Source: p-htafr6t4nz

discussion: settled
