---
id: p-xyuapuixyo
title: dispatch.mjs execute's ket qua khong enforce [DONE]/[BLOCKED] contract o code -- toan bo repo chi…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch.mjs execute's ket qua khong enforce [DONE]/[BLOCKED] contract o code -- toan bo repo chi co DUY NHAT 1 mention cua 2 token nay, va no nam trong 1 COMMENT (src/setup/registrations.mjs:1091), khong phai code that su kiem tra. Xac nhan song 2 lan: (1) dispatch fgos-coding-implement out-of-process cho tsk-3av qua agy -- worker exit code 1, stdout rong, stderr chi co "Error: timeout waiting for response", KHONG co [DONE]/[BLOCKED] nao ca -- nhung git log cho thay worker THAT RA da commit real work truoc khi crash o khau bao cao cuoi. Driver (toi) phai tu lam forensics (git log/git show --stat/chay lai npm test) de phan biet "mat viec that" voi "crash luc bao cao, viec van con" -- khong co cach nao re hon.

De xuat (da verify: field ket qua cua dispatch execute hien KHONG co field "outcome" nao dang bi doc o noi khac trong src/ -- them field moi la an toan, additive, khong pha vo consumer nao): sau khi worker process exit, dispatch.mjs execute tu scan stdout tail tim 2-token [DONE]/[BLOCKED]. Khong thay ca hai -> tra ve outcome:"unsignaled" kem HEAD sha truoc va sau lan dispatch (driver doc duoc ngay "HEAD da doi, co commit moi -> crash luc bao cao, viec con" thay vi tu chay 3 lenh forensics). DUNG bien "unsignaled" thanh loi cung -- chi flag, khong fail, vi worker crash SAU KHI commit la ket qua hop le nhung can nguoi/driver xac nhan.

Pham vi ro: chi sua o dispatch.mjs execute's own return-shape build (khong dung tie vao Iron Law/verify/return -- do la viec khac).

Xac nhan lan thu 3 (2026-08-20, tsk-vuj): dispatch fgos-coding-implement out-of-process cho tsk-vuj qua agy that bai 2 lan lien tiep, ca hai lan deu "Error: timeout waiting for response" -- lan 1 giua chung, lan 2 ngay sau khi worker in "I will wait for `npm test` to complete." Ca hai lan HEAD khong doi (chua co commit nao), nhung file da duoc sua dung tren dia (working tree) -- phai tu chay git status/git diff/diff giua 4 file mirror de xac nhan noi dung dung va khong bi trung lap truoc khi tin. Diem moi so voi 2 lan truoc: xac nhan them nguyen nhan goc cua timeout la npm test cua repo nay chay ~5-6 phut, dai hon timeout phan hoi rieng cua agy -- xem item rieng ve van de nay (dispatch executor timeout ngan hon npm test runtime).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4oq
old status: blocked
kind: bug
deps: none
refs: docs/history/dispatch-execute-unsignaled-outcome/plan.md, docs/history/dispatch-execute-unsignaled-outcome/RESEARCH.md
