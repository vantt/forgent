---
id: p-4kb3vesfpo
title: "AUDIT (heavy): tsk-2x9's retrospective-synthesis commit (45aa107f) absorbed tsk-1r3's real code fix"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Found via RESEARCH.md (docs/history/retrospective-synthesis-merge-corruption/RESEARCH.md, tsk-2oy round 1): commit 45aa107f ('docs(tsk-2x9): retrospective synthesis') is a 2-parent merge commit -- parent 1 is c9fd87ad (tsk-2xt's own prior retrospective-synthesis), parent 2 is 8f760c58bf1ca018d7f4c6e2908836f90b1e42b2 ('fix(tsk-1r3): explicit semanticRelatedness:0 in decompose's refined priority pass') -- same stray-MERGE_HEAD-absorption shape tsk-2oy fixed the root cause of, but MORE SEVERE than the other 3 sibling audit items (tsk-67t/tsk-4dy/tsk-3u8): the absorbed content here is a real CODE fix (fix(tsk-1r3)), not docs -- the same severity class as tsk-4v6's own original loss that tsk-2oy was filed for. Not yet individually verified: (1) is tsk-1r3's real fix (the semanticRelatedness:0 change in decompose's priority pass) genuinely intact on main today -- confirm via git diff/cat-file AND by checking the actual behavior (does decompose's refined priority pass currently have this fix or the old bug it was supposed to remove), (2) did tsk-2x9's own retrospective-synthesis doc write survive and get properly tagged via fgos compound. Discovered while implementing tsk-2oy; the root-cause fix (MERGE_HEAD guard) already landed, this item is the per-instance audit CONTEXT.md D1 named as a required follow-up -- prioritize this one first among the 4 siblings given real code (not just docs) may be at risk.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5z9
old status: blocked
kind: bug
deps: none
refs: tsk-2oy
