---
id: p-yau6ay7zi3
title: "AUDIT: tsk-1q5's retrospective-synthesis commit (a23ec8a1) absorbed a 'merge main into fgw/tsk-13m'"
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

Found via RESEARCH.md (docs/history/retrospective-synthesis-merge-corruption/RESEARCH.md, tsk-2oy round 1): commit a23ec8a1 ('docs(tsk-1q5): retrospective synthesis') is a 2-parent merge commit -- parent 1 is 14861841 (tsk-59b's own prior retrospective-synthesis), parent 2 is a1d0a9921664c3cd86451da5d2f51d00485e6324 ('Merge branch 'main' into fgw/tsk-13m') -- same stray-MERGE_HEAD-absorption shape tsk-2oy fixed the root cause of. NOTE this second-parent commit is a self-sync merge ('main into fgw/tsk-13m'), not a feature commit -- possibly the tsk-psb-documented pattern (docs/explanation/why-checkmergestillresolves-can-false-positive-after-a-root-branch-prune.md, 'fourth case') where a decomposed item's own branch only ever records a 'merge main back into itself to sync' commit, in which case this absorption may be benign (no real content at risk) rather than a genuine loss -- needs real investigation, not assumed either way. Not yet individually verified: (1) whether tsk-13m (or whatever root that sync commit belongs to) lost any real content, (2) did tsk-1q5's own retrospective-synthesis doc write survive and get properly tagged via fgos compound. Discovered while implementing tsk-2oy; the root-cause fix (MERGE_HEAD guard) already landed, this item is the per-instance audit CONTEXT.md D1 named as a required follow-up.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4dy
old status: blocked
kind: bug
deps: none
refs: tsk-2oy
