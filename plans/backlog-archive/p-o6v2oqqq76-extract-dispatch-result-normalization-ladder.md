---
id: p-o6v2oqqq76
title: "## Extract dispatch result normalization ladder"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

## Extract dispatch result normalization ladder

Hiện result truth nằm rải trong executeExecutorCli: stdout token [DONE]/[BLOCKED], unsignaled fallback, git head before/after, adapter status. Tách thành helper nhỏ, test riêng, giữ ladder hiện tại: reported/legacy-signal/inferred về mặt behavior nhưng chưa thêm confidence field nếu chưa có reader.

Scope: src/runner/dispatch/cli.mjs hoặc module sibling dưới src/runner/dispatch/.

Acceptance:
- Quoted/backtick [DONE] không false-positive.
- No-token worker vẫn trả outcome:"unsignaled" với headBefore/headAfter.
- Herdr sentinel không bị lẫn với worker signal.
- Không thêm write-only telemetry.

Verify:
node --test test/runner/dispatch.test.mjs test/runner/herdr-spawn-adapter.test.mjs

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2tr
old status: blocked
kind: chore
deps: none
refs: none
