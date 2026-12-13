---
id: p-upbgq42cfy
title: checkAcceptanceEvidenceTraceable (src/state/work.mjs) requires an acceptance clause's evidence to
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

checkAcceptanceEvidenceTraceable (src/state/work.mjs) requires an acceptance clause's evidence to cite a real, already-existing path under the main checkout's CURRENT disk state, but this check fires at edit/add write-time and is also enforced as a pre-flight before merge (assertAcceptanceEvidence, per docs/explanation/why-approve-checks-acceptance-evidence-before-merging-not-after.md). Result: an item can never cite its own brand-new deliverable files as acceptance evidence, since those files do not exist on the main checkout until AFTER the merge that this same check gates -- found while returning tsk-1hy, had to cite pre-existing precedent files (.fgos/events.jsonl, src/state/events.mjs) instead of the actual new script/docs. No skill doc (fgos-code-implement, fgos-planning, fgos-validating) warns about this constraint, costing two blind retries to discover it by trial and error. Consider either documenting the required pattern (cite precedent, never your own new files) explicitly in fgos-code-implement's Return step, or relaxing the pre-merge path check to also resolve against the item's own worktree/branch tree.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-38tl
old status: todo
kind: bug
deps: none
refs: none
