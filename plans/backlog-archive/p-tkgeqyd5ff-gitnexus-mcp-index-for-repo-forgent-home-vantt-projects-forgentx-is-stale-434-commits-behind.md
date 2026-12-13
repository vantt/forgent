---
id: p-tkgeqyd5ff
title: GitNexus MCP index for repo forgent (/home/vantt/projects/forgentX) is stale — 434 commits behind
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

[CẬP NHẬT 2026-08-09 -- quét tsk-36i] TIỀN ĐỀ ĐÃ CŨ. Item ghi index chậm 434 commit sau HEAD với lastIndexed 251d0b5. Thực tế đo lúc quét: .gitnexus/meta.json cho lastCommit 4ce7a967862bb14ad1d71a00589d26459a73727a, indexedAt 2026-08-09T08:20:39.545Z -- đã re-index sáng nay, chỉ chậm 39 commit. Vấn đề BỀN VỮNG không phải con số mà là KHÔNG CÓ GÌ BÁO con số đó: fgos tool query trả status "present" không kèm trường freshness, và check tool-registry-configured của doctor không thể trả passed:false (src/setup/registrations.mjs:326-345, cả ba nhánh return đều passed:true). Đọc lại item trước khi làm. Bằng chứng đầy đủ: plans/reports/project-instability-scan-260809-1608-ship-faster-stability-report.md. --- MÔ TẢ GỐC GIỮ NGUYÊN BÊN DƯỚI --- GitNexus MCP index for repo forgent (/home/vantt/projects/forgentX) is stale — 434 commits behind HEAD (last indexed 251d0b5). This produced a wrong "0 upstream callers" answer from impact({target:"withMergeEphemeralWorktree", direction:"upstream"}) during tsk-46a's implementation, when grep found 4 real call sites (src/runner/promote-engine.mjs:72, bin/fgos.mjs:2799/3150/3371). Need: run gitnexus analyze (or node .gitnexus/run.cjs analyze) to refresh the index for this repo so future impact-analysis queries are trustworthy again.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1lg
old status: todo
kind: chore
deps: none
refs: none
