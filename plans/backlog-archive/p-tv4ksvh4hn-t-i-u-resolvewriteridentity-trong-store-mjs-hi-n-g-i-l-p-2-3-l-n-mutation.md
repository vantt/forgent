---
id: p-tv4ksvh4hn
title: "Tối ưu resolveWriterIdentity trong store.mjs: hiện gọi lặp 2-3 lần/mutation…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Tối ưu resolveWriterIdentity trong store.mjs: hiện gọi lặp 2-3 lần/mutation (addWork/editWork/moveWork/moveStage/recordCall/recordCallReturn đều tự resolveWriterIdentity(dir) rồi appendEventCore bên trong events.mjs lại resolveWriterIdentity(dir) lần nữa để tính field src) trong lúc đang giữ events.lock — case PID-fallback (không có FGOS_SESSION_ID) tốn tới 3 lần shellout 'ps' mỗi lần gọi, nhân 2-3 lần = tới 9 lần ps cho MỘT mutation, kéo dài critical section, tăng chờ đợi cho writer khác — đi ngược mục tiêu giảm tranh chấp của tsk-3ve (Tầng A multi-file event log). Fix: resolve identity đúng 1 lần/mutation ở entrypoint, truyền {id, source} xuống resolveWriterLogPath/appendEventCore/payload.writer thay vì để mỗi hàm tự gọi lại — đổi signature xuyên suốt store.mjs (7 call site) + events.mjs's appendEventCore, không phải fix vài dòng nên tách item riêng. Phát hiện từ vòng review độc lập cuối trước khi merge tsk-3ve vào main (2026-08-24).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1yb
old status: todo
kind: bug
deps: none
refs: none
