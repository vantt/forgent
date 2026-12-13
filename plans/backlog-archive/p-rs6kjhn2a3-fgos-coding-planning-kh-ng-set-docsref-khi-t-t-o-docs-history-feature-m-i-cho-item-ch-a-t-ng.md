---
id: p-rs6kjhn2a3
title: fgos-coding-planning không set docsRef khi tự tạo docs/history/<feature>/ mới cho item chưa từng
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-coding-planning không set docsRef khi tự tạo docs/history/<feature>/ mới cho item chưa từng qua exploring (discovery verdict clear) -- làm assertPlanEvidence (store.mjs) không tìm ra plan.md ở approve time cho item risk=heavy.

Triệu chứng thật (tsk-bc7, 2026-08-15/16): item risk=heavy, discovery verdict clear (bỏ qua exploring hoàn toàn -- không CONTEXT.md, không docsRef). fgos-coding-planning tự tạo docs/history/tsk-49i-iron-law-port-followup-audit/plan.md (tên theo feature/tính năng, không theo id) rồi hand off qua fgos-coding-validating, gate approve bình thường, fgos plan --verdict pass-through chạy OK, fgos return OK -- tới lúc fgos approve <id> mới refuse thật: 'work "tsk-bc7" cannot move to "delivered" -- risk:heavy but no plan.md found on branch "fgw/tsk-bc7" (checked docs/history/tsk-bc7/plan.md); write one before landing.'

Nguyên nhân: assertPlanEvidence (src/state/store.mjs:499-518) chỉ tìm plan.md ở đúng 2 chỗ -- work.docsRef + '/plan.md' (nếu docsRef có set) hoặc docs/history/<id>/plan.md (path cứng theo id). fgos-coding-planning's Bootstrap step (SKILL.md bước 1) chỉ ĐỌC docsRef để tìm feature dir đã có sẵn -- không bao giờ GHI nó khi tự tạo dir mới cho item chưa có CONTEXT.md/docsRef (nhánh clear-discovery). Vì tôi đặt tên dir theo feature-slug thay vì theo id, cả 2 candidate path của assertPlanEvidence đều miss, dù plan.md có tồn tại thật, đã commit thật, đã qua gate validateApprove thật.

Workaround đã dùng cho tsk-bc7: git mv plan.md về đúng docs/history/<id>/plan.md, commit, retry approve -- qua được. Nhưng đây là workaround per-item, không phải fix gốc.

Fix thật (chưa làm): fgos-coding-planning nên hoặc (a) luôn đặt tên feature dir theo item id khi item chưa có docsRef (bỏ tự do đặt tên feature-slug cho nhánh này), hoặc (b) tự gọi 'fgos edit <id> --docs-ref docs/history/<feature>/' ngay sau khi tạo dir mới, nếu item.docsRef còn rỗng. CLI đã có sẵn 'fgos edit --docs-ref' (bin/fgos.mjs:1623) -- chỉ chưa skill nào trong nhánh clear-discovery gọi nó.

Liên hệ (không dep cứng, khác consumer/khác skill cần sửa, sửa độc lập được): tsk-61j -- CÙNG gốc (docsRef không bao giờ được set trên một số code path) nhưng KHÁC consumer (tsk-61j: citesRealEvidence trong decompose.mjs's HEAVY_RISK D-ID bypash; item này: assertPlanEvidence trong store.mjs's heavy-tier delivered-gate) và KHÁC skill cần sửa (tsk-61j: fgos-exploring; item này: fgos-coding-planning, vì nhánh clear-discovery không bao giờ chạy qua fgos-exploring).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4sx
old status: blocked
kind: bug
deps: none
refs: none
