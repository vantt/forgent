---
id: p-7vhcyxj2zy
title: Split fgos-coding-implement into a driver half and a worker half, add the provider-neutral worker…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Split fgos-coding-implement into a driver half and a worker half, add the provider-neutral worker contract with fixed status tokens and cold-pickup refusal, and point the dispatch template at it through a per-domain registry seam.

D5 (CONTEXT.md): hợp đồng có HAI TẦNG và chúng phủ phạm vi KHÁC nhau -- phải viết sao cho ranh giới đó đọc ra được, đừng trộn làm một.
 - Nửa GENERIC (chỉ là phần thực thi, không claim việc khác, ranh giới, cold-pickup refusal, token trả về cố định, gate/quyết định thuộc người): áp cho CẢ HAI lớp đơn vị -- gồm cả ad-hoc task <scope>#p<n> và research fan-out branch, những thứ không có claim/worktree/verify.
 - Nửa CODING-SPECIFIC (git commit, ranh giới worktree, verify là lệnh shell): CHỈ áp cho lifecycle-bearing (work + child-work).

D6: hợp đồng là đầu ra của MỘT builder biết kind (xem tsk-2uf-1), nên đừng viết nó theo kiểu chỉ đúng cho work item.

Ràng buộc cách viết (upstream pi): token cố định là mẫu số chung thấp nhất cho executor chỉ có print-mode -- viết sao cho KHÔNG cấm đường một kênh trả về có cấu trúc khi provider có (pi --mode json/rpc). Beehive v2.7.0 còn đi xa hơn token: worker trả một fenced JSON Result form {outcome, commit, files, tests, deviations} BÊN CẠNH status token, và cells finish --report validate đúng năm khoá đó (khoá lạ bị từ chối, khoá thiếu bị nêu tên) -- nguyên văn: 'Tending reads the form, never parses worker prose'. Đó là đích đến, token là bước đầu.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2uf-2
old status: blocked
kind: feature
deps: tsk-2uf-1
refs: docs/history/dispatch-activation-and-handoff-redesign/CONTEXT.md, docs/history/dispatch-activation-and-handoff-redesign/plan.md
