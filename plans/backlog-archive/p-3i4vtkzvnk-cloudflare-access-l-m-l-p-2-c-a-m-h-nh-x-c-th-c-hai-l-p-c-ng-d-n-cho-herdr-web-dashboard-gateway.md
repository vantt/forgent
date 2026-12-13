---
id: p-3i4vtkzvnk
title: Cloudflare Access làm LỚP 2 của mô hình xác thực hai lớp cộng dồn cho herdr web dashboard gateway
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cloudflare Access làm LỚP 2 của mô hình xác thực hai lớp cộng dồn cho herdr web dashboard gateway (docs/history/herdr-web-dashboard/CONTEXT.md D8, nắn lại bởi docs/history/herdr-web-dashboard-plan-realignment/CONTEXT.md D8). Đây là item tái tạo của tsk-18to (đã wontfix trong lần chạy cụm 2026-08-15 vì optional, nay người dùng yêu cầu làm thật) -- tsk-ldb (cha cũ) đã delivered nên item này đứng độc lập, không có parent.

Lớp 1 hiện là Authorization: Bearer token có sẵn trong gateway (herdr-plugin/src/gateway.rs, đã hiện thực từ tsk-7l9 -- token một-máy-một đọc từ ~/.fgos/config.json gateway.token, so sánh constant-time, thiếu token là từ chối truy cập). Quyết định D13 (docs/history/herdr-web-dashboard-plan-realignment/CONTEXT.md) đã khoá giữ Bearer, không thêm cookie-session.

PHẠM VI: thêm Cloudflare Access JWT verification làm credential THAY THẾ khi không có Bearer hợp lệ VÀ team_domain+aud đã cấu hình -- cộng dồn, không loại trừ lẫn nhau (đúng theo D8 gốc). Port nguyên idiom đã kiểm chứng thật từ /home/vantt/projects/herdr-gateway (crate herdr-go, file src/web/cf_access.rs) -- verify chữ ký JWT thật (RS256 against JWKS tại {team_domain}/cdn-cgi/access/certs, cache JWKS, validate exp/iss/aud/nbf), không chỉ check header có mặt. Mọi thất bại auth trả 404 câm (không phân biệt lý do, chống oracle).

Bối cảnh môi trường (D7, đã khoá): các máy cùng mạng riêng LAN/Tailscale, HTTP thuần, không TLS trong v1. cf-access hữu ích khi gateway phải phơi ra ngoài mạng riêng đó -- đây chính là ngưỡng D13 ghi lại.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-6arn
old status: blocked
kind: task
deps: none
refs: none
