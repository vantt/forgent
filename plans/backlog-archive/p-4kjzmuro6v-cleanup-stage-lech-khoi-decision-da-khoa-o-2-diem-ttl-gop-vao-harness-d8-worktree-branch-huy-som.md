---
id: p-4kjzmuro6v
title: "Cleanup stage lech khoi decision da khoa o 2 diem: TTL gop vao harness D8, worktree/branch huy som"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cleanup stage lech khoi decision da khoa work-item-status-delivered-retrospective-cleanup o hai diem doc lap. Day la restore-to-decision, khong phai thay doi thiet ke.

LECH 1 - TTL bi gop vao harness cua D8. D8 khoa dung HAI check cho cong cleanup->done: (1) code van con merged tren main, (2) retrospective that su tao ra noi dung. TTL KHONG nam trong hai check do. D7 dat TTL o vi tri khac han: no la thoi han park, mot tien de de duoc chay harness. Nguyen van D7: "run only after TTL elapses AND the cleanup->done harness (D8) passes" - hai ve noi bang AND. Implementation gop ca ba vao mot mang reasons trong assessCleanupReadiness (src/state/cleanup-harness.mjs:132), va bin/fgos.mjs case cleanup park sang blocked tren bat ky check nao fail.

Bang chung tu .fgos/events.jsonl: 6 vu cleanup->blocked trong toan bo lich su (tsk-3b3, tsk-1ca, tsk-3w3x, tsk-3o3, tsk-3xo, tsk-5y5). 6/6 co reason la TTL, 0/6 do check cua D8. Ca 6 hien van dang blocked, khong item nao tung recover. 4/6 bi park trong vong 3-20 giay sau khi vao cleanup. Vu moi nhat 2026-08-05T03:12:53. Day dung la trang thai ket ma D8 viet ro la "never a silent stuck state".

Hau qua may: blocked khong nam trong TAIL_RESOLVED_STATUSES (src/state/frontier.mjs:221, dung theo D13) nen item da merged bi tut tu resolved ve unresolved - statusCategory lat ve in-progress, dependent cho gia du code da tren main, va isCandidate cua cleanup-pool chi nhan status cleanup nen item khong bao gio duoc nhat lai.

Guard hien tai khong du: cleanup-pool.mjs duoc dung len (tsk-dvc) de ne dung bug nay, tu header module ghi ro vay. Nhung tsk-dvc delivered 2026-08-02T11:23:54, va 3/6 vu park xay ra SAU moc do (tsk-3o3 08-02T14:44, tsk-3xo 08-04, tsk-5y5 08-05). Guard dat o caller thi cac caller khac van bypass - trai voi one-door-write (CTR001).

LECH 2 - thu ma cleanup duoc giao bao ve da bi huy tu truoc. Pinned term cua cleanup trong CONTEXT.md: "a TTL-bounded park state for worktree reclamation, deliberately delayed (not synchronous with merge) so a post-merge incident can still reuse the worktree". Thuc te: cleanupMergedBranch chay ngay luc merge (bin/fgos.mjs:2632) va goi git branch -d; docstring cua chinh no ghi worktree checkout "normally already torn down by the runner at propose-time (loop.mjs finally)". Do tren du lieu that: 0/55 item dang o status cleanup con worktree, 1/55 con branch (tsk-47e - va dung cai duy nhat do lai la cai se fail check merge cua D8). plan.md:137-138 cua chinh feature nay da ghi phai doi call site removeWorktree/removeDispatchWorktree tu synchronous sang cleanup - chua lam, khong phai bi descope.

Nghia la voi domain coding - domain duy nhat dang chay that - stage cleanup hien chay rong. Khong phai stage vo dung: D5 khoa ro bon status la cong doan chung domain-agnostic, moi domain ap dung bien phap cleanup rieng qua harness/skill layer. Van de la bien phap cua domain coding chua duoc noi vao.

Chi phi dang tra: TTL 7 ngay x ~23 item delivered/ngay = khoang 160 item park thuong truc o cleanup. Hien khong mua duoc gi, vi Lech 2.

DA XEM XET VA BAC: them canh blocked->cleanup. D2 da can nhac va bac dung - duoi thiet ke khoa, cleanup->blocked chi no khi hong that, ma hong that thi hoac rework (->todo/doing) hoac bo (->wontfix); ca "park oan" khong ton tai. No chi ton tai vi Lech 1. Sua Lech 1 thi canh do thua, dung nhu D2 noi. Cuu 6 item ket dung blocked->delivered, chinh D2 dat ra lam mechanical retry.

Tach thanh 2 con: (1) tach TTL khoi harness D8, (2) doi diem huy worktree/branch ve cleanup. Con 2 phu thuoc con 1.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1q1
old status: blocked
kind: bug
deps: none
refs: none
