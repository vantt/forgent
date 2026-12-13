---
id: p-i2ujh6u6xu
title: "Silent event loss: 7 lệnh fgos decision exit 0 nhưng event không bao giờ xuất hiện trong…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Silent event loss: 7 lệnh fgos decision exit 0 nhưng event không bao giờ xuất hiện trong .fgos/events.jsonl (2026-08-23 ~10:29-10:33Z, session shaping tsk-3ve, cwd = worktree .claude/worktrees/tsk-3ve-OMTJaD, verb: fgos decision --id tsk-3ve --relation none, 7 event TA-D0..TA-D6). Phát hiện chỉ nhờ fgos context-render trả 9 hàng thay vì 16 — không cơ chế nào tự báo. Bằng chứng đã điều tra tại chỗ: (1) git log --all -S 'TA-D0:' trên .fgos/events.jsonl = 0 commit — không checkpoint nào từng chứa các event này; (2) seq interleaving của các session khác trong đúng cửa sổ 10:29-10:33Z contiguous không gap (seq 23339-23350 liền mạch) — log chính KHÔNG bị revert/regrow trong cửa sổ đó; (3) không tìm thấy event trong bất kỳ store nào khác: mọi .claude/worktrees/*/.fgos/events.jsonl (grep toàn bộ), ~/.fgos chỉ có config.json, worktree phiên này không có .fgos; (4) truncation guard không fire, main-checkout-guard-warnings.jsonl không entry mới; (5) 9 decision ghi sau đó cùng session/cùng cwd/cùng shape lệnh (21:20-21:36, TA-D7..TA-D15) landed bình thường. Kết luận tạm: khác tsk-1vc (mất SAU khi ghi, để lại gap seq) — ở đây event có vẻ chưa từng chạm log chính, hoặc ghi vào nơi không truy ra được, trong khi CLI vẫn exit 0. Nghi vấn đáng soi trước tiên: fgos shell wrapper resolve --dir khi chạy từ linked worktree (cùng ngày invocation-faults.jsonl ghi nhiều store-missing từ session khác với --dir trỏ vào chính worktree — argv thật trong log), và mọi đường exit-0-nhưng-nuốt-write trong append path. Khắc phục tình huống đã làm: re-record 16/16 với read-back verification, đã vào checkpoint dac3a795. Related, KHÔNG attach dep: tsk-1vc (class silent-loss, delivered), tsk-3ve (Tầng A multi-file — fix cấu trúc dài hạn; incident này đã log thành decision relation touches:tsk-1vc trên tsk-3ve).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-21fy
old status: todo
kind: bug
deps: none
refs: none
