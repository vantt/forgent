---
id: p-fu3jy65ksb
title: docs/routing-handoff-contract.md's D3 (never trust worker self-report, always independently re-run…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

docs/routing-handoff-contract.md's D3 (never trust worker self-report, always independently re-run verify via goal-check.mjs) trích dẫn "docs/history/phase-2-routing/CONTEXT.md D3/D4" làm nguồn quyết định, nhưng file đó không còn tồn tại trong repo (đã xác nhận bằng find, không có ở main checkout). Rationale còn sống sót duy nhất hiện nay là pattern vay mượn từ upstream project "beehive" (docs/distillery/sources/beehive.md, entry goal-check-every-done-yourself, framed quanh threat "moved not passed" của một hệ thống swarm nhiều worker) -- không phải lý do fgOS-specific. Qua thảo luận với fable agent hôm nay (2026-08-24), xác nhận D3 THẬT SỰ cần thiết cho fgOS nhưng vì lý do khác beehive: threat model thật của fgOS là worker drift không cố ý (không phải worker adversarial trong swarm), với 2 bằng chứng thật đã verify trực tiếp trong repo: (1) agy cwd bug (docs/history/agy-cwd-fidelity/RESEARCH.md) -- agy spawn bỏ qua cwd đúng, tiếp tục operate trên worktree của item KHÁC (fgw/tsk-1lv), exit thành công nhưng nội dung sai hoàn toàn; (2) fanout worktree race (đã ghi nhận ngay trong .agents/skills/fgos-fanout/SKILL.md dòng 159-166: "Real incidents have found that this harness's own worktree-isolation state is held at session level..."). Ngoài ra premise "luôn có người review trước merge nên không cần re-verify" không đúng với cách hệ thống thực tế vận hành (batch unattended tự-duyệt, ưu tiên #2 "Release con người" của chính fgOS hướng tới giảm người ngồi canh). Đề xuất: viết lại "Lịch sử quyết định" của area spec liên quan (routing/runner) với 3 bằng chứng fgOS-specific này thay cho trace bắt buộc về beehive, để D3 có rationale tự đứng được mà không cần lần ngược sang upstream project khác mới hiểu vì sao.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3i6
old status: blocked
kind: bug
deps: none
refs: none
