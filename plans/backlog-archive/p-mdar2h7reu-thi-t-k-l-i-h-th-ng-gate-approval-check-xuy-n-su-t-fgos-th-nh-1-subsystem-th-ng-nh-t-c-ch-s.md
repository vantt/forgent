---
id: p-mdar2h7reu
title: Thiết kế lại hệ thống gate/approval-check xuyên suốt fgOS thành 1 subsystem thống nhất, có chủ sở…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Thiết kế lại hệ thống gate/approval-check xuyên suốt fgOS thành 1 subsystem thống nhất, có chủ sở hữu rõ ràng -- hiện tại có ít nhất 5 gate độc lập nằm rải rác 3 file không liên quan (src/state/gate-bypass.mjs's canAutoApprove/canAutoApproveMergedGate cho contextApprove/validateApprove; src/intake/plan.mjs's keywordRiskGate/blastRadiusGate riêng, không dùng chung hàm với gate-bypass.mjs; src/evolve/iron-law.mjs's hard-gate check riêng cho merge-time) -- chỉ dùng chung 1 danh sách HEAVY_KEYWORDS, không chia sẻ logic/state/abstraction nào khác. Không ai "sở hữu" toàn bộ bộ gate này, nên từng gate tự phát triển riêng, không biết gate khác tồn tại, dẫn tới đúng 2 loại lỗi thật đã xác nhận:

(1) từ tsk-1am: 2 bề mặt hỏi độc lập cho CÙNG 1 quyết định (validateApprove gate + resolvePlan's own heavy-risk gate/keywordRiskGate) không đọc được record của nhau -- người đã duyệt gate 1, gate 2 vẫn hỏi lại y hệt câu đó vì không biết gate 1 đã duyệt. Xác nhận sống 2 lần cùng ngày (tsk-4kw trước, tsk-3av hôm nay).

(2) từ tsk-13r: validateApprove gate được thiết kế theo luật "một chiều" (mỗi tiêu chí chỉ được đẩy về hướng hỏi THÊM, không bao giờ được đẩy về hướng hỏi ÍT hơn) -- đây là tính chất an toàn có ý, nhưng nghĩa là KHÔNG THỂ nhét tín hiệu "người đã engage nhiều, bớt hỏi" vào đúng gate đó mà không phá vỡ đảm bảo an toàn của nó. Muốn giảm ma sát thật sự phải là 1 cơ chế tách biệt, không phải sửa gate hiện có.

Yêu cầu từ người dùng: không vá từng điểm riêng lẻ nữa -- cần 1 thiết kế tổng quát xuyên suốt toàn hệ thống cho toàn bộ "gate concept" (bao gồm cả 5 gate đã liệt kê, không chỉ 2 cái trên), và phải có 1 bộ phận/module chuyên trách sở hữu nó thật sự (không còn nằm rải rác mỗi nơi một kiểu, "người này không hiểu người kia"). Đây là việc kiến trúc/thiết kế thật, cần fgos-coding-shaping (thảo luận mở, nhiều vòng) trước khi khoá hướng đi, không phải 1 patch có thể nhảy thẳng vào planning.

Nguồn: docs/history/tsk-1am-heavy-risk-gate-duplicate-approval/RESEARCH.md, docs/history/tsk-13r-validateapprove-tier-ceiling-friction/RESEARCH.md, và discovery-verdict của cả 2 item này (2026-08-20).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3me
old status: todo
kind: bug
deps: none
refs: none
