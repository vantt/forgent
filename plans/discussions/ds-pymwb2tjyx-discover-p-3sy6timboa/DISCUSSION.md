---
id: ds-pymwb2tjyx
title: "Discovery: Move invocation faults onto the record contract (observe, priority low; L10 rest of the ops-metrics plan)"
status: settled
source:
  - p-3sy6timboa
created: 2026-12-25
case: wf-run-1798159799565-4dccb26a
---

# Discovery: Move invocation faults onto the record contract (observe, priority low; L10 rest of the ops-metrics plan)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Remaining work: declare a fault record kind, have fgos_observe::invocation_fault write it through RecordDoor, and make the invocation-faults source (used by `metrics faults` and the harness) read records. The Node-writer part of 'Done when' is already met. The item's line about failed friction writes, and an earlier plan's note that the move would remove that channel, are out of date: no Rust code writes a friction failure into the fault log, and failed record writes are counted in writer health.

## 4. Quyết định đã chốt

**D1**

> Keep what the writer already guarantees: it never panics or reports an error to the caller, never creates .fgos/, falls back to the main checkout's store, never records argument values, and throttles identical faults. The record store's directory helper creates a missing .fgos, so the writer must pick an existing store before it calls the door.

**D2**

> The shared vector file stays the proof of argv shape, message redaction and store choice; its recordKeyOrder and log-file path rows change with the record shape.

**D3**

> Accepted consequence of writing through the door: a fault can be dropped on a registry load failure or a lock wait over 500 ms, where the plain append would have landed it. The writer is already best effort.

**D4**

> Keep append_capped or move it with its other caller: the accounts audit log in the execution engine uses it.

**D5**

> Left to planning: how argv, cwd and message map onto attrs or redacted detail; prune declaration and retention in place of the 1 MiB cap; whether old log lines are migrated or dropped.

## Hand-off

**Outcome (the item as written)**

> Move invocation faults onto the record contract (observe, priority low; L10 rest of the ops-metrics plan)
> 
> 
> # Why
> 
> `.fgos/logs/invocation-faults.jsonl` has two writers (Rust `invocation_fault.rs`, Node `invocation-fault-log.mjs`) and its own line shape; `metrics faults` reads it, and it is the side channel a failed friction write lands in.
> 
> # Done when
> 
> A fault is a declared kind written through the record door by the Rust writer; the Node writer retires with the last Node verb (its `doors` row); `metrics faults` reads records; the shared vector file stays the one proof of the argv shape.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-observe -p fgos && node scripts/run-tests.mjs test/observe/invocation-fault-log.test.mjs && node scripts/run-tests.mjs test/event-store/triggers.test.mjs

**Evidence**

> docs/platform/observe/spec.md:90 - there is one writer, the Rust one; the Node writer src/observe/invocation-fault-log.mjs was removed (git 8b8c023a49, 2026-12-16, deleted the Node observe facades)
> packages/component-authority/model/doors/record-a-malformed-call.yaml:9 - the doors row allows only invocation_fault.rs and carries debt: []
> packages/observe/rust/src/invocation_fault.rs:233 - record_with writes one JSON line to the log, with throttle and redaction
> packages/observe/rust/src/invocation_fault.rs:132 - with no existing .fgos the writer records nothing, so the move to the record store loses no no-store case
> packages/observe/rust/src/shard.rs:111 - store_dir with create=true creates the .fgos, observe and store components
> apps/fgos/src/invocation_doors.rs:20 - the host's fault calls all go through fgos_observe::invocation_fault::record
> packages/observe/rust/src/sources/invocation_faults.rs:31 - the source reads the log file directly
> packages/observe/rust/src/metrics_cli/faults.rs:28 - `metrics faults` reads through that source
> packages/observe/rust/src/scorecard.rs:290 - scorecard consumes source invocation-faults, kind host.fault
> packages/observe/rust/src/record/store/door.rs:25 - the door waits at most 500 ms for the lock; door.rs:285 turns a registry load failure into a failed write
> docs/platform/observe/spec.md:166 - a refused or dropped friction write returns ok:false and is counted in writer health; only the deleted Node client wrote friction-write-failed into invocation-faults
> plans/261203-0930-tier-3-event-store-observe-session-host-protocol/plan.md:159 - earlier note that moving faults onto the door removes the channel for failed door writes and no-store faults
> packages/execution/engine/src/accounts/state.rs:558 - second caller of append_capped

Source: p-3sy6timboa

discussion: settled
