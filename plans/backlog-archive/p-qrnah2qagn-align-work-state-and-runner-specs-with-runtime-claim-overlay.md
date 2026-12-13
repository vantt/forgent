---
id: p-qrnah2qagn
title: "## Align work-state and runner specs with runtime claim overlay"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

## Align work-state and runner specs with runtime claim overlay

Sửa docs/specs đang mô tả claim như durable todo -> doing. Code hiện tại đã retire durable claim-time doing; doing là effective status từ active runtime claim overlay, còn durable settlement đi thẳng từ pre-claim status sang final status. Cập nhật docs/specs/runner.md và docs/specs/work-state.md để phản ánh đúng claimWork, runtime-coordination, settleClaim.

Scope: docs only.

Acceptance:
- Docs nói rõ "new claims do not durably write into doing".
- Phân biệt durable status vs effective status.
- Startup reap/session/human claim behavior được mô tả đúng.

Verify: node --test test/state/runtime-coordination.test.mjs test/runner/claim-port.test.mjs

Note: resubmit of tsk-4kn, whose entire fgOS event history was lost to a shared-main-checkout truncation incident (13:42-13:44Z) before it could return -- see tsk-38i for the tracked bug class. The actual doc correction was already implemented, verified (47/47), and committed on git branch fgw/tsk-4kn (commits ef2dd826, cff86806, 83eb4065, 8d28f3ba) -- this resubmission drives a fresh item to reapply and formally return that already-proven diff.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4kn
old status: blocked
kind: bug
deps: none
refs: none
