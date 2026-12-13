---
id: p-3aqrp6nytg
title: fgos-code-implement chi dinh 'fgos ask' lam duong park khi gap verify hong, nhung FSM khong co canh
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

fgos-code-implement chi dinh 'fgos ask' lam duong park khi gap verify hong, nhung FSM khong co canh blocked -> awaiting-human nen dung luc can nhat thi khong park duoc.

Trieu chung that (tsk-1opx, 2026-08-11): 'fgos return' phat hien verify khong chay duoc va day item sang blocked. Skill fgos-code-implement noi ro cho ca nay: 'A prose description instead of a runnable command is not this skill's problem to invent a substitute for -- that is a shaping defect from fgos-planning; park the item and say so rather than inventing a check.' Nhung khi goi 'fgos ask' thi bi tu choi:

  fgos: transitionWork: no transition from "blocked" to "awaiting-human" for work "tsk-1opx".
  -- valid targets from "blocked" are: todo, doing, awaiting-approval, delivered, wontfix

Nghia la: phuong an khac phuc ma skill chi dinh la bat kha thi ngay tai trang thai ma chinh 'fgos return' vua dat item vao. Agent bi ket giua ba dieu: khong park duoc, khong duoc retry mu (red flag cua chinh skill do), va khong duoc tu doi verify (da bi khoa va gate-approve). Duong duy nhat con lai la dung han va hoi nguoi ngoai luong state -- dung cai ma stage/skill le ra phai ghi lai duoc.

Van de thu hai, cung goc: 'fgos return' xu ly loi cu phap shell (exitStatus 2, '/bin/sh: 1: Syntax error') y het mot verify fail that. Hai thu can phan biet: mot cai la code sai, mot cai la verify khong chay duoc. Gop chung lam item bi gan nhan blocked sai ban chat, va nguoi doc backlog sau nay khong biet duoc dau la regression that.

Quan he voi tsk-1r6: cung mot lop loi -- duong park sang awaiting-human khong ton tai tu trang thai ma he thong thuc su roi vao -- nhung khac source state va khac caller. tsk-1r6 la putInAwaiting tu status 'proposed' (HEAVY_RISK gate trong resolveDecompose). Cai nay la 'fgos ask' tu status 'blocked' (fgos-code-implement sau khi return). Nen ra soat mot luot xem con state nao khac cung thieu canh nay thay vi va tung ca.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-365
old status: todo
kind: bug
deps: tsk-1r6
refs: none
