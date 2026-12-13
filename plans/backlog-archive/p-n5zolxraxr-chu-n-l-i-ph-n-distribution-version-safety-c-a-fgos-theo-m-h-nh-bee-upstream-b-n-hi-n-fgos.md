---
id: p-n5zolxraxr
title: "Chuẩn lại phần distribution/version-safety của fgOS theo mô hình bee upstream đã bàn: hiện fgOS…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Chuẩn lại phần distribution/version-safety của fgOS theo mô hình bee upstream đã bàn: hiện fgOS cài mặc định qua npm install -g github:vantt/forgent — một bản global duy nhất cho cả máy, mọi project chỉ gọi fgos từ PATH (docs/specs/distribution.md). Đây chính là mô hình 'legacy shared location' mà bee đã chủ động khai tử (quyết định 0025 + docs/knowledge/areas/onboarding/release-identity-and-version-parity.md R17: nguồn loại này giờ chỉ được report/migrate, không bao giờ dùng ngầm làm nguồn) vì nó tạo đúng vấn đề: 2 project trên 1 máy muốn 2 version fgOS khác nhau thì đụng nhau, không project nào pin được version riêng.

Gateway herdr-fgos (herdr-plugin/src/gateway.rs, spawn_fgos_verb/build_fgos_command) đã sẵn kiến trúc đúng hướng: mỗi lần gọi đều resolve root.join('bin/fgos.mjs') + set current_dir(root) tươi theo project đích, không cache/không dùng path toàn cục — nếu mỗi project vendor bản fgos riêng (chế độ project-local install đã có sẵn flag trong docs/specs/distribution.md, chỉ chưa là default) thì gateway sẽ tự động chạy đúng version của từng project mà không cần sửa code gateway. Lưu ý: tsk-2ok (gateway multi-project D2) đã soi phần version-skew ở tầng gateway/routing và kết luận không phải điểm gãy — item này bổ khuyết phần tsk-2ok chưa xét: tầng distribution/onboarding.

Nhưng fgOS hiện thiếu hoàn toàn tầng bảo vệ version mà bee đã có (grep toàn repo không thấy downgrade/version-parity liên quan): không có R15-tương-đương (chặn downgrade — so version installer đang chạy với version project đã ghi, từ chối toàn bộ apply nếu cũ hơn hoặc không đọc được), không có R16 (drift theo fingerprint nội dung từng file đã vendor), không có R17 (phân loại nguồn: canonical dev checkout / project's vendored copy / installed package / legacy shared location / unrecognized), không có R21/R22 (parity fail-closed: mọi projection trong 1 project phải cùng 1 version mới được báo thành công), không có R27 (dọn file lib đã retired khỏi project khi apply).

Cần: (1) đổi default install sang project-local (flag đã có), để mỗi project thật sự vendor bản fgos của riêng nó thay vì phụ thuộc global npm; (2) thêm bản ghi version + fingerprint per-project (tương tự .bee/onboarding.json) và refuse-downgrade/report-drift trước khi gateway spawn verb — dịch nguyên bộ nguyên lý R15/R16/R17/R21 của bee sang cho fgOS. Đây là đề xuất kiến trúc (chưa quyết định implement), cần khảo sát/discovery trước.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1fp
old status: doing
kind: bug
deps: tsk-2ok
refs: none
