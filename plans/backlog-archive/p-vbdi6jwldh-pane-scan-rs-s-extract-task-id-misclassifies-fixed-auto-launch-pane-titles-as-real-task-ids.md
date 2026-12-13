---
id: p-vbdi6jwldh
title: pane_scan.rs's extract_task_id misclassifies fixed auto-launch pane titles as real task ids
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

herdr-plugin's pane_scan.rs::extract_task_id (id-shaped label guard, used by the dashboard's In-Process pane tracking) accidentally matches the fixed, non-id-shaped auto-launch pane titles tsk-57q introduced (fgos-auto-merge, fgos-auto-retro, fgos-auto-cleanup) and tsk-2ja's fgos-auto-discover-<id>, because is_valid_id's grammar (pick.rs:47-67) is just hyphen-joined lowercase-alnum segments with no tsk-style prefix requirement -- so these literal fixed titles structurally pass it. Confirmed live in pane_scan.rs's own tests (is_valid_id_s_grammar_happens_to_accept_the_fixed_operation_titles_too, pane_has_label_is_additive_even_though_extract_task_id_also_matches_these_titles). Effect: parse_pane_list will surface a bogus task-id entry (e.g. fgos-auto-merge) whenever one of these auto-launch panes is live, which app.rs's refresh_pane_state/orphan-detection may then misclassify as an orphaned pane for a nonexistent work item. Not fixed as part of tsk-57q/tsk-2ja since it requires a real design call on the shared id/label grammar (e.g. reserving the fgos-auto-* prefix, or having extract_task_id require a real registered id) that's out of either item's own scope.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4ab
old status: todo
kind: bug
deps: none
refs: none
