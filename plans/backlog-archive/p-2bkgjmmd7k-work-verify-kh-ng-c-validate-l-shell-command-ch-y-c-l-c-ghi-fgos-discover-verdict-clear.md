---
id: p-2bkgjmmd7k
title: work.verify không được validate là shell command chạy được lúc ghi (fgos discover --verdict clear
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

work.verify không được validate là shell command chạy được lúc ghi (fgos discover --verdict clear --verify, fgos gate-approve --verify, fgos edit --verify) -- chỉ nhận bất kỳ string non-empty nào. Lỗi chỉ lộ ra rất trễ, lúc fgos return/approve thực sự exec verify qua /bin/sh -c: verify dạng văn xuôi có dấu ngoặc đơn '(...)' gây Syntax error: '(' unexpected, item bị move sang blocked. Phát hiện thật lúc return tsk-3xo (tự viết verify dạng mô tả thay vì lệnh thật). Đề xuất: sanity-check verify bằng cách thử parse (vd node vm hoặc sh -n) ngay lúc ghi vào các verb trên, báo lỗi sớm thay vì để tới lúc return/approve mới vỡ.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1yt
old status: doing
kind: bug
deps: none
refs: none
