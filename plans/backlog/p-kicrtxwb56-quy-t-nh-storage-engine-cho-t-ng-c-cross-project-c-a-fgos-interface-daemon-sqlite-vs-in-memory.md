---
id: p-kicrtxwb56
title: Quyết định storage engine cho tầng đọc cross-project của fgOS interface daemon (SQLite vs in-memory
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Quyết định storage engine cho tầng đọc cross-project của fgOS interface daemon (SQLite vs in-memory cache-trong-RAM). Bối cảnh: tsk-7l9 + docs/history/fgos-interface-daemon/CONTEXT.md D1/D2 đã khoá kiến trúc daemon là MỘT tiến trình gateway+orchestrator sống dài hạn mỗi máy, quản nhiều project/repo trên máy đó — nhưng D1-D5 chưa hề chọn storage engine cho tầng đọc. Daemon cần phục vụ query/aggregate xuyên NHIỀU project cùng lúc cho nhiều client (herdr TUI, web dashboard tsk-54j) — rollup/triage/ready hiện tại là JS loop hand-rolled qua từng .fgos/events.jsonl riêng biệt của từng project, chi phí nhân theo số project mỗi lần dashboard poll. Cần khảo sát và quyết định: có nên thêm một tầng index/cache có thể query được (SQLite hoặc in-memory index, đối chiếu repository-harness:durable-sqlite-layer -- SQLite gitignored, rebuild từ changesets/JSONL committed, ghi DB+changeset cùng transaction) BÊN TRONG daemon để phục vụ query cross-project, hay daemon tự giữ cache-trong-RAM per-project là đủ. Đây là scope hẹp hơn luật đã khoá 2026-07-13 (docs/distillery/porting-log.md hàng changeset-event-sourcing, status planned -- db chỉ được vào khi là view; truth ở JSONL committed; rebuild từ zero), lần đầu có bằng chứng ngưỡng friction cụ thể (cross-project aggregate, không phải chỉ single-project replay cost mà tsk-3jh/tsk-49e đã giải bằng byte-offset snapshot).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-tlp
old status: todo
kind: feature
deps: none
refs: none
