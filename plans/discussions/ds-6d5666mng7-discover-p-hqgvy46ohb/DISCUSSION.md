---
id: ds-6d5666mng7
title: "Discovery: fgos faults: read surface for the invocation-fault log"
status: settled
source:
  - p-hqgvy46ohb
created: 2026-12-25
case: wf-run-1798161858765-0d8441e6
---

# Discovery: fgos faults: read surface for the invocation-fault log

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The invocation-fault log already has a read verb in the Rust host, `fgos metrics faults [--class] [--since] [--until] [--limit]`, which answers the triage question for tsk-1wdf. No implementation is needed; close the row as already delivered (superseded).

## 4. Quyết định đã chốt

**D1**

> Do not add a top-level `fgos faults`: the Observe architecture decision moved `faults` under `metrics` with no backward compatibility.

**D2**

> No code change is in scope for this row; how to close it through the work-item door is the caller's call.

## Hand-off

**Outcome (the item as written)**

> fgos faults: read surface for the invocation-fault log
> 
> 
> # Why
> 
> [MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).
> 
> ---
> 
> fgos faults: read surface for the invocation-fault log
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-1wdf
> old status: blocked
> kind: feature
> deps: none
> refs: none

**Verify command**

> cargo test -p fgos-observe every_verb_reads_flags_one_way_json_is_a_no_op_and_bad_input_is_named && cargo test -p fgos-observe test_invocation_faults_source

**Evidence**

> packages/observe/rust/src/metrics_cli/faults.rs:12 - dispatch_faults filters by class and window and returns count, byClass, records
> packages/observe/rust/src/metrics_cli/mod.rs:108 - the `faults` subcommand is routed to dispatch_faults
> apps/fgos/src/routing.rs:86 - the host exposes the metrics subcommand list, which includes faults
> packages/observe/rust/src/sources/invocation_faults.rs:31 - reads the store's invocation-faults.jsonl
> docs/platform/observe/decisions/observe-component-architecture.md:40 - the old faults command moved to metrics, no backward compatibility
> docs/platform/observe/spec.md:94 - faults is a documented fgos metrics subcommand

Source: p-hqgvy46ohb

discussion: settled
