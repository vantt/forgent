---
id: p-j7zv3wpx7o
title: plugins/fgOS/skills/merge-loop/SKILL.md dòng 204 (playbook verify-fail-post-merge, bước 5) ghi
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

plugins/fgOS/skills/merge-loop/SKILL.md dòng 204 (playbook verify-fail-post-merge, bước 5) ghi 'fgos move <id> --to proposed' là cửa phục hồi FSM cho blocked -> proposed. Trạng thái 'proposed' không tồn tại trong status-fsm.mjs (grep xác nhận: không match). Xác nhận bằng thực tế khi drive tsk-1wr: fgos move tsk-1wr --to proposed --expect blocked bị từ chối với lỗi 'no transition from blocked to proposed for work tsk-1wr -- valid targets from blocked are: todo, doing, awaiting-approval, delivered, wontfix'. Cửa đúng để retry approve sau khi xác nhận verify-fail-post-merge là flake là 'awaiting-approval' (trạng thái mà case approve trong bin/fgos.mjs đọc vào để thử merge lại) -- đã dùng thực tế fgos move tsk-1wr --to awaiting-approval --expect blocked, thành công, retry approve landed sạch. Sửa dòng 204-206 của SKILL.md: đổi 'proposed' thành 'awaiting-approval' trong cả câu lệnh và tên cửa FSM được mô tả. Không đổi logic gì khác trong playbook, chỉ sửa tên trạng thái sai.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3q8
old status: blocked
kind: bug
deps: none
refs: none
