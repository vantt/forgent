---
id: p-kgul2on5ln
title: Hợp đồng heading "## Locked decisions" giữa plan.mjs (bên đọc) và fgos-coding-exploring/SKILL.md
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Hợp đồng heading "## Locked decisions" giữa plan.mjs (bên đọc) và fgos-coding-exploring/SKILL.md (bên viết) chưa bao giờ được viết ra, nên 31/275 CONTEXT.md đang có D-ID vô hình với máy — và lần này guard fail OPEN, không phải fail closed.

BÊN ĐỌC: src/intake/plan.mjs:159 (và :344) slice bảng quyết định bằng regex literal TIẾNG ANH /##\s*Locked decisions([\s\S]*?)(?:\n##\s|$)/i.

BÊN VIẾT: .agents/skills/fgos-coding-exploring/SKILL.md bước 3 bảo viết "the locked decisions table with D-IDs" nhưng KHÔNG ghim heading phải là đúng chuỗi đó. Prose repo này chủ yếu tiếng Việt nên session viết "## Quyết định đã khoá" là hành vi tự nhiên — tái hiện sống 2026-08-15 trong chính phiên shaping tsk-1y6: agent viết heading tiếng Việt, ba guard tắt im lặng, chỉ phát hiện vì tình cờ đi đọc normalizeChild trước khi bàn giao.

ĐO THẬT trên toàn repo (find docs/history -name CONTEXT.md): tổng 281 file, 275 file có D-ID, 244 file reader đọc được, 31 file GUARD TẮT IM LẶNG (11%). Ví dụ nặng nhất: docs/history/gate-approve-vs-movenext-semantics/CONTEXT.md có 14 D-ID vô hình; các ca khác gồm tsk-1d9-pre-commit-hook-ttl-split (7), phase-2-status-category-schema (6), tsk-2ub-fsm-refusal-remedy-and-wontfix-reach (5), tsk-49u-coding-classify-intake-retirement (5), skill-prose-verify-standard (5).

HẬU QUẢ — ba guard thành no-op, không log, không cảnh báo. normalizeChild (plan.mjs:198) bọc kiểm citation trong "if (lockedDecisionIds instanceof Set && lockedDecisionIds.size > 0)", nên tập rỗng làm cả khối bị nhảy qua: một child có action ghi D-ID KHÔNG TỒN TẠI (typo hoặc hallucination) vẫn được nhận — đúng cái guard tsk-3xd D2 dựng lên để chặn executor bị dispatch mù. Thêm findUncoveredLockedDecisions (:344) luôn trả rỗng tức "mọi quyết định đều có người nhận" dù không ai nhận, và phần trích footprint từ cùng slice cũng không thấy đường dẫn nào.

VÌ SAO NGHIÊM TRỌNG HƠN TIỀN LỆ: cùng lớp bug với tsk-5hg (đã ghi trong docs/explanation/gate-bypass-design.md — chứng minh logic bên đọc đúng không nói gì về việc có ai ghi đúng hợp đồng không, phải kiểm riêng), nhưng tsk-5hg là "## Outstanding questions" fail CLOSED: thiếu heading thì bắt hỏi người, phiền mà an toàn. Cái này fail OPEN: thiếu heading thì guard biến mất. Tỷ lệ hỏng trùng nhau đáng chú ý (11% cả hai lần).

HƯỚNG CHƯA CHỐT, cần shaping chứ không phải patch, vì ba lối có chi phí khác hẳn nhau: (a) ghim heading literal vào bước 3 của fgos-coding-exploring/SKILL.md (rẻ nhất, nhưng chỉ chặn file MỚI, 31 file cũ vẫn mù); (b) nới regex bên đọc để chấp nhận cả biến thể tiếng Việt (sửa được cả file cũ lẫn mới, nhưng biến một hợp đồng chặt thành đoán ngôn ngữ); (c) làm tập rỗng thành tín hiệu ồn thay vì im lặng — vd fgos doctor báo khi một CONTEXT.md có D-ID trong prose mà slice rỗng, giữ nguyên regex chặt nhưng lỗi không còn vô hình. Chọn (b) hay (c) là quyết định thật về việc hợp đồng nên chặt hay khoan dung, không nên tự chọn trong một bản vá.

Phát hiện trong lúc validating tsk-1y6. Không chặn tsk-1y6 (CONTEXT.md của nó đã sửa heading và verify lại rút được 9/9 D-ID).

=== CẬP NHẬT 2026-08-15, SAU KHI ĐO THÊM: khung "ba hướng cần shaping" ở trên ĐÃ LỖI THỜI, item này LÀM LUÔN ĐƯỢC ===

Mô tả gốc trình bày ba hướng (a)/(b)/(c) như thể cần cân nhắc. Đo thêm hai phép đo thì hướng (b) bị bác dứt khoát và phạm vi thu nhỏ lại rõ ràng — không còn quyết định sản phẩm nào cần người.

ĐO 1 — độ sống của 31 file mù: 0 file thuộc item CÒN MỞ. 30 thuộc item đã đóng (done/wontfix/delivered/retrospective/cleanup), 1 không map được docsRef. Nghĩa là guard bị mù hiện KHÔNG gây phơi nhiễm sống nào; toàn bộ rủi ro còn lại là hướng về tương lai — file CONTEXT.md tiếp theo có ai đó viết heading tiếng Việt.

ĐO 2 — các biến thể heading thật đang dùng (mẫu từ chính các file mù): "## Quyết định đã chốt" (docs/history/tsk-1ia/CONTEXT.md), "## Quyết định đã khoá", và "## 2. Quyết định đã khoá (D1-D10, giữ đủ lịch sử — D4-D8 đã bị supersede, không xoá)" (docs/history/gate-approve-vs-movenext-semantics/CONTEXT.md). Tức ít nhất hai cách diễn đạt khác nhau CỘNG tiền tố số.

HƯỚNG (b) — nới regex bên đọc để chấp nhận biến thể tiếng Việt — BỊ BÁC. Lý lẽ duy nhất bênh nó là "sửa được cả file cũ", mà file cũ đều đã chết (ĐO 1). Còn ĐO 2 cho thấy nới regex là mở một danh sách đoán không điểm dừng (hai phrasing + tiền tố số + bất kỳ cách viết nào sau này), biến một hợp đồng chặt thành trò đoán ngôn ngữ, để phục vụ những file không ai còn đọc. Thêm nữa nó ÂM THẦM đổi hành vi cho 30 bản ghi lịch sử: các guard đang bị bỏ qua sẽ bật lên, và child từng cite D-ID không tồn tại có thể bắt đầu bị từ chối.

PHẠM VI THẬT, đã chốt, không cần bàn thêm:
1. Ghim heading literal "## Locked decisions" vào bước 3 của .agents/skills/fgos-coding-exploring/SKILL.md (nguồn canonical; .claude/skills là bản sinh ra qua npm run build:skills, phải build lại và commit cả hai — xem test/skills/fgos-mirror.test.mjs). Đây là toàn bộ phần sửa thật vì rủi ro còn lại là hướng tương lai.
2. Thêm một test canh gác cùng họ với test/scripts/check-decision-citation-drift.test.mjs (đã có tiền lệ, KHÔNG dựng cơ chế mới): fail khi một CONTEXT.md có D-ID trong prose mà slice "## Locked decisions" rỗng. Đây là thứ làm lần lệch sau kêu to thay vì im lặng — đúng bài học tsk-5hg mà docs/explanation/gate-bypass-design.md đã ghi: ghim bên viết mà không ai kiểm thì hợp đồng vẫn chưa được bảo chứng.
3. Đổi heading 30 file cũ sang "## Locked decisions" — thuần cơ học, giá trị thấp, nhưng cần nếu muốn test ở (2) chạy vô điều kiện thay vì phải lọc theo trạng thái item. Nghiêng làm luôn cho test đơn giản. LƯU Ý khi làm: script đếm ban đầu tính "D-ID xuất hiện bất kỳ đâu trong file", nên vài file trong 31 có thể là dương tính giả — chúng chỉ TRÍCH D-ID của feature khác chứ không có bảng quyết định của riêng mình. Phải mở từng file xác nhận có bảng thật trước khi đổi heading, không sed mù.

KHÔNG LÀM: nới regex bên đọc (đã bác ở trên); thêm check vào fgos doctor (đây là lint tài liệu chứ không phải sức khoẻ setup — test là nhà đúng hơn và không phải đăng ký config mới).

Cỡ việc sau khi thu hẹp: một câu prose + một file test + một lượt đổi heading có kiểm tra từng file.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3xog
old status: blocked
kind: bug
deps: none
refs: none
