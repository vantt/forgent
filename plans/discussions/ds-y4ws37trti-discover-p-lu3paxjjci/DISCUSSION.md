---
id: ds-y4ws37trti
title: "Discovery: Gc of dead runs does not handle the PID-namespace case"
status: settled
source:
  - p-lu3paxjjci
created: 2026-12-24
case: wf-run-1798108960460-29660ffd
---

# Discovery: Gc of dead runs does not handle the PID-namespace case

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The attempt sweep judges a run recorded in another PID namespace as unknown, so it never frees a live one, but it can keep a dead one forever: no closed.json is written and retention never prunes it. The anchor rule that should prove death is specified and implemented in judge(), but attempt domain records do not carry an anchor, and a changed boot id is never reached after a namespace mismatch.

## 4. Quyết định đã chốt

**D1**

> Scope 'gc over runs' to the adopt attempt sweep and unit-run retention; release tickets are separate work.

**D2**

> On the same host, a recorded boot id that differs from the current one proves death even when the PID namespace differs.

**D3**

> Carry the existing pidns anchor into the attempt domain record and binding, chained for nested runs, so a dead outer namespace proves the run dead.

**D4**

> A live, absent or unreadable anchor stays unknown and the run is held; no namespace-inode scan is used as a death proof (decision of 2026-10-16).

**D5**

> An unanchored foreign-namespace record stays held until reboot.

## Hand-off

**Outcome (the item as written)**

> Gc of dead runs does not handle the PID-namespace case
> 
> 
> # Why
> 
> land-and-disk-reliability criterion 11 named the case where a run's pid belongs to another PID namespace and liveness cannot be judged; it stays unhandled.
> 
> # Done when
> 
> A gc over runs whose pid is in another namespace neither frees a live run nor keeps a dead one forever.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Verify command**

> cargo test -p fgos-process -p fgos-holder-lock -p fgos-run-supervisor

**Evidence**

> packages/process/rust/src/facts.rs:230 - a foreign pidNs returns unknown unless an anchor is dead, before the boot id comparison at line 240
> packages/process/rust/src/facts.rs:57 - ProcTuple::to_record writes anchor: None
> packages/holder-lock/rust/src/predecessor.rs:120 - domain records are parsed into a ProcTuple with no anchor field
> packages/run-supervisor/rust/src/adopt.rs:257 - a scan leaves any attempt whose domain is not Empty as running
> packages/run-supervisor/rust/src/adopt.rs:642 - domain_of answers from the recorded domain; an unjudgeable one is not Empty
> packages/run-supervisor/rust/src/controller/sweep.rs:1 - retention prunes only unit runs whose attempts are all closed (unit_run_prunable)
> packages/run-supervisor/rust/src/gate/unix.rs:680 - the gate sets FGOS_PIDNS_ANCHOR; no production Rust reader of it was found
> docs/platform/process/spec.md:67 - the spec says records written inside a namespace carry the anchor

Source: p-lu3paxjjci

discussion: settled
