---
id: p-h2sgo24wc3
title: "Phase 2 multi-domain schema: tách status thành 2 field status(label, domain-specific, dùng validate"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Phase 2 multi-domain schema: tách status thành 2 field status(label, domain-specific, dùng validate move qua bảng transition RIÊNG của từng domain)/statusCategory(foundation, ~6 giá trị cố định backlog/todo/in-progress/review/completed/canceled, đóng băng lúc ghi event, KHÔNG derive-on-read, dùng cho mọi cơ chế domain-agnostic: compound-learn/bài học lúc đóng/outcome-friction/frontier-ready/rollup/discovery-judge). Cùng pattern áp cho kind -> kindCategory nếu enum hóa kind (ưu tiên thấp hơn, kind chưa tham gia transition/gate nào). Cộng domainFields nested per-domain ({coding:{}, marketing:{}}, optional-additive, validate qua fieldSchema khai trong DOMAINS registry nếu domain có khai). Đây là supersede THẬT base-workflow-model D1-D3 (domain giờ sở hữu bảng transition status của chính nó, không còn 1 bảng fsm.mjs chung cho mọi domain) -- cần decision record mới đúng khuôn 0024 supersede 0006, viết TRƯỚC khi code, liệt kê đủ mọi consumer fsm.mjs/STATUSES hôm nay (frontier.mjs, runner, pull-door take/return, rollup, CLI display...) trước khi đổi. Đầy đủ 10 round phân tích + lý do từng lựa chọn: plans/reports/research-260730-0931-work-item-schema-multi-domain-upgrade-report.md mục 6 (Tổng quát hóa: category vs label) + mục Thứ tự triển khai Phase 2. Nên explore CHUNG 1 vòng fgos-exploring với tsk-3p1 (marker RUL12 mở-dependent) -- không tách 2 vòng riêng, vì cùng đụng src/state/store.mjs và cùng loại xung đột '1 status trả lời 2 câu hỏi khác nhau'. Độc lập kỹ thuật với tsk-2rp (Phase 1, verifyKind) -- đụng subsystem khác (fsm.mjs vs goal-check.mjs), không tranh file, làm trước/sau/song song đều được.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-38t
old status: blocked
kind: feature
deps: none
refs: plans/reports/research-260730-0931-work-item-schema-multi-domain-upgrade-report.md, docs/specs/work-state.md, docs/explanation/work-item-lifecycle-and-domain-model.md, docs/decisions/0024-doi-ten-status-proposed-thanh-awaiting-approval.md, src/state/work.mjs, src/state/workflow-stage-graphs.mjs, src/state/status-fsm.mjs, src/state/store.mjs, src/state/frontier.mjs, docs/history/status-proposed-rename/CONTEXT.md, tsk-3p1, docs/history/phase-2-status-category-schema/DISCUSSION.md#design
