---
id: p-sdzgscswa3
title: merge list reports blockedOnSync but approve never checks it -- the automated merge path can
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

merge list reports blockedOnSync but approve never checks it -- the automated merge path can deadlock where the manual one succeeds

Measured 2026-08-11: across the whole `case 'approve'` block in bin/fgos.mjs, the number of references to needsSync, driftStatus, mergeReadiness or blockedOnSync is zero. So an item that `fgos merge list` reports as blockedOnSync merges without complaint through `fgos approve <id>`. The two doors disagree about whether the same item is mergeable, and nothing tells a user that.

This is not theoretical -- it produced a real deadlock this session. tsk-2sr could not merge because its resolved root fgw/tsk-3cx showed needsSync. The root could not sync because sync-root merges the root branch INTO main and runs the goal-check on the staged result, and that check failed on content only the leaf branch fixed. So: leaf waits on root sync, root sync fails on content only the leaf carries. `fgos merge next`, including the auto-sync-a-clean-blockedOnSync-root branch added by tsk-4qu, cannot break this -- its auto-sync hits the same failing verify. The only exit was invoking `fgos approve tsk-2sr` by name, precisely because approve skips the sync check.

Two things to decide, not assumed here: (a) is approve's lack of a sync check deliberate -- a lower-level door on purpose -- or an oversight; (b) either way, should merge next detect the circular case (root needs sync, sync blocked by content a pending leaf fixes) and either merge the leaf first or report the cycle, instead of reporting nothing actionable. Today a caller sees only "nothing ready to merge" with no path forward, which is the same class of silent dead end tsk-4qu already fixed once for the simpler drift case.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-40y
old status: todo
kind: task
deps: none
refs: none
