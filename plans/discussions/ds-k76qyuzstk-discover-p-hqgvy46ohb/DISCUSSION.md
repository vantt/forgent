---
id: ds-k76qyuzstk
title: "Discovery: fgos faults: read surface for the invocation-fault log"
status: settled
source:
  - p-hqgvy46ohb
created: 2026-12-25
case: wf-run-1798161745964-5d07b75b
---

# Discovery: fgos faults: read surface for the invocation-fault log

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item asks for a read surface for the invocation-fault log, and the Rust host already has one: `fgos metrics faults`. This answers the triage question recorded for tsk-1wdf. Recommendation: close the row as superseded, with no code work. Residue outside the item's ask: docs/reference/fgos-faults-read-surface.md still documents the removed Node verb and writer, and the manifest says 'newest first' while the handler returns records in file order (oldest first).

## 4. Quyết định đã chốt

**D1**

> Do not re-add a top-level `fgos faults` verb; `fgos metrics faults` is the one door.

**D2**

> Treat the row as superseded (already delivered through the metrics verb), not as new implementation work.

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

> cargo test -p fgos-observe

**Evidence**

> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:292 - tsk-1wdf is decided by whether the invocation-fault log has a read verb in the Rust host
> packages/observe/rust/src/metrics_cli/faults.rs:12 - dispatch_faults reads the log and returns count, byClass and records, with --class, --since, --until, --limit
> packages/observe/rust/src/metrics_cli/mod.rs:108 - the `faults` subcommand is routed to that handler
> packages/host-runtime/contracts/command-manifest.json:302 - `faults` is published under metrics with effect read
> packages/observe/rust/src/sources/invocation_faults.rs:31 - the source reads the store's invocation-faults log and returns an empty list when it is missing
> docs/platform/observe/spec.md:94 - the spec lists `faults` among the native `fgos metrics` subcommands
> docs/platform/observe/spec.md:90 - the Node writer was removed with every Node verb; the Rust writer is the only one
> docs/reference/fgos-faults-read-surface.md:11 - still names src/cli/invocation-fault-log.mjs and the `fgos faults` verb

Source: p-hqgvy46ohb

discussion: settled
