---
id: p-n7267un7xu
title: Cập nhật status header doing-coordination-redesign.md sau khi tsk-40m delivered + audit sweep xác…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cập nhật status header doing-coordination-redesign.md sau khi tsk-40m delivered + audit sweep xác nhận không còn gap

Kind: bug (docs accuracy — stale status có thể gây hiểu lầm là chưa implement)
Risk: standard (docs-only trừ khi audit lộ gap thật, khi đó tách item mới, không mở rộng scope tại chỗ)

## Vấn đề

docs/architect/doing-coordination-redesign.md dòng 3 ghi "Status: design target" (ngày tạo 2026-08-25), nhưng:

- Item tsk-40m (chính là công việc implement redesign này) đã status:delivered, mergedInto:main, mergedSha 401a2282ee381b5c2831e6f4d7538e834ada6503.
- docs/history/runtime-claim-doing-separation/CONTEXT.md (context gốc của tsk-40m) đã tự đánh dấu SUPERSEDED, trỏ sang chính file doing-coordination-redesign.md, với bảng D1-D6 "Locked decisions" xác nhận đã chốt và implement.
- Code thật đã cài: runtime claim overlay (src/state/runtime-coordination.mjs), durable work.attempt record (src/state/store.mjs, src/state/replay.mjs), releaseClaimOnExecuting retired thành no-op (src/intake/plan.mjs:537), anti-loop đếm work.attempt(phase:execute) (src/runner/anti-loop.mjs:65), reclaim liveness thật (src/runner/claim-liveness.mjs), và 1 P1 fix sau đó (commit e4d269bf) đóng nốt gap ask/answer ghi durable doing — đã repro + verify trên CLI thật.
- 6 file khác trong src/ trích dẫn tên doc này như spec sống đang áp dụng, không phải mục tiêu tương lai.

Nhãn "design target" không được flip lại sau khi ship — gây hiểu lầm cho người/agent đọc sau (đã tự xảy ra 1 lần: 1 vòng review độc lập gắn nhãn "[CONFLICT, cần xác nhận]" cho đúng chỗ này).

## Việc cần làm

1. Audit sweep theo đúng "## 17. Review Checklist" đã có sẵn trong chính doc (grep các pattern: `to: "doing"`, `expectedStatus: "doing"`, `awaiting-human -> doing`, `status === "doing"`, `statusCategory === "doing"`, `releaseClaimOnExecuting`) trên toàn bộ src/ — phân loại MỌI hit còn lại là 1 trong 5 loại đã định nghĩa (effective status presentation / durable attempt history / migration code / test fixture / bug). Nếu có hit chưa phân loại được → dừng, báo cáo riêng, KHÔNG tự sửa hành vi trong item này.
2. Đối chiếu "## 15. Acceptance Criteria" (14 mục) của doc với hành vi thật — xác nhận từng mục pass bằng evidence cụ thể (file:line hoặc test), không suy đoán.
3. Nếu bước 1-2 xác nhận sạch: sửa dòng 3 của docs/architect/doing-coordination-redesign.md từ "Status: design target" thành trạng thái phản ánh đúng thực tế (v.d. "Status: implemented — shipped via tsk-40m, mergedSha 401a2282..."), giữ nguyên toàn bộ nội dung kỹ thuật khác của doc (đây vẫn là spec sống, không phải archive).
4. Thêm 1 dòng cross-reference 2 chiều: doing-coordination-redesign.md trỏ ngược về docs/history/runtime-claim-doing-separation/ (nguồn CONTEXT/plan/RESEARCH gốc), và ngược lại xác nhận CONTEXT.md's SUPERSEDED banner vẫn đúng, không cần sửa.
5. Nếu bước 1-2 lộ ra ít nhất 1 gap thật (hit không phân loại được, hoặc 1 trong 14 acceptance criteria không pass) — KHÔNG tự sửa code trong item này. Ghi rõ finding, để trạng thái doc nguyên "design target", và submit 1 item con riêng cho gap đó.

## Acceptance criteria

- Toàn bộ pattern trong §17 Review Checklist của doc được grep và phân loại tường minh (liệt kê trong PR/commit message hoặc 1 bảng ngắn, không cần file riêng).
- 14 mục "## 15. Acceptance Criteria" của doc được đối chiếu với evidence cụ thể, kết quả pass/fail ghi rõ.
- Nếu pass sạch: dòng status header được sửa, còn lại nội dung doc byte-identical trừ header + cross-reference thêm ở bước 4.
- Nếu có gap: doc giữ nguyên "design target"/hoặc note rõ "partially implemented" kèm danh sách gap, và có item con mới track riêng gap đó.

## Verify

grep 7 pattern ở §17 trên src/ + review log kết quả; không cần chạy test suite mới nếu không sửa code — nếu bước 5 phát sinh sửa code thật (không nên, ngoài scope), item đó tự có verify riêng.

## Footprint

docs/architect/doing-coordination-redesign.md
(có thể thêm 1 dòng vào docs/history/runtime-claim-doing-separation/CONTEXT.md nếu cross-reference ngược cần)

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1sl
old status: blocked
kind: bug
deps: none
refs: none
