---
id: p-grx2ijzlr5
title: Nắn lại kế hoạch cụm herdr web dashboard (tsk-ldb, docs/history/herdr-web-dashboard/plan.md) vì
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Nắn lại kế hoạch cụm herdr web dashboard (tsk-ldb, docs/history/herdr-web-dashboard/plan.md) vì phần server đã bị lệch thực tế do fgw/tsk-ldb fork từ điểm cách xa main hơn 550 commit. Trong lúc đó main đã có tsk-7l9 fgOS interface daemon hoàn tất và merge (status retrospective): herdr-plugin/src/gateway.rs (50.5K) đã triển khai xong một gateway REST thật với 17 route dưới /v1 (work CRUD, move, ask, answer, take, return, approve, reject, ready, rollup, graph, state/digest, sessions, runner/tick, contract), auth một-token-mỗi-máy đọc từ ~/.fgos/config.json gateway.token (thiếu token là từ chối khởi động), hợp đồng OpenAPI thật tại docs/contracts/fgos-gateway-api-v1.yaml, và đã đăng ký doctor/setup check cho gateway.token/gateway.port (tsk-4r1, src/setup/registrations.mjs). Gateway không có SSE/WebSocket, chỉ có /state/digest làm cheap-poll trả data_hash.

Việc cần làm, đọc lại toàn bộ plan.md của cụm rồi sửa cho khớp thực tế hiện tại, không tự chế: (1) tsk-48w (P1 config+doctor/setup registration cho web server) và tsk-k4v (P2 webserver core + auth lớp 1) đã bị thay thế bởi gateway có sẵn -- đóng cả hai (wontfix hoặc superseded, ghi rõ item nào thay thế và bằng chứng) chứ không để ai vô tình pick rồi xây một HTTP server thứ hai không cần thiết. (2) tsk-5jr (P3 taskboard) và tsk-4id (P4 task detail) cần nắn lại mô tả: chuyển từ viết trong herdr-fgos Rust binary (D1 cũ của tsk-ldb, đã bị tsk-7l9 D8 đóng) sang web client độc lập gọi API gateway /v1 qua HTTP, và trích docs/contracts/fgos-gateway-api-v1.yaml làm nguồn hợp đồng thay vì tự mô tả endpoint. (3) tsk-18to (P5 cf-access) cần soi lại so với cách gateway.rs đã làm auth thật để xác nhận còn đúng scope không. (4) Chưa có project frontend nào tồn tại (không vite.config, không tailwind.config, không herdr-plugin/web/) -- cần một item mới dựng bộ khung client (vite+TypeScript+Tailwind theo quyết định đã chốt ở gate tsk-3x6, dùng stitch sinh layout ban đầu) đọc contract fgos-gateway-api-v1.yaml. (5) UI spec vừa merge (docs/ui-spec/, tsk-3x6) có màn Edit a work item (M03) nhưng gateway không có route edit nào trong 17 route hiện có -- cần quyết định thêm route edit vào gateway hay bỏ Edit khỏi v1, và đây là một câu hỏi thật cho người, không tự chốt. (6) Mô hình sự kiện trong docs/ui-spec/15-system-events.md giả định server đẩy (work.changed, question.opened...) nhưng gateway chỉ có /state/digest cheap-poll không có SSE/WebSocket -- sửa lại contract block cho khớp cơ chế polling thật.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-6d2
old status: blocked
kind: bug
deps: tsk-ldb
refs: none
