---
id: p-huzpf4yadp
title: "Known limitation, chi ghi nhan/track, KHONG code: diem tach \"shaping\" (-> fgos-planning) vs"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Known limitation, chi ghi nhan/track, KHONG code: diem tach "shaping" (-> fgos-planning) vs "proving" (-> fgos-validating) trong stage decompose dua tren tin hieu thu 3 (artifact/lineage ton tai hay chua -- plan.md da approve chua, children da tao chua), khong phai stage/status, va tin hieu nay khong co o dau trong DOMAINS registry (workflow-stage-graphs.mjs) ca -- chi ton tai duoi dang prose hardcode ben trong fgos-planning/fgos-routing.

## Nguon that (khong suy doan)

Phat hien + phan tich day du da co san trong plans/reports/internal-research-260804-1230-routing-coding-driving-domain-gap-plan-report.md, muc 7.4 (diagram) + muc 8 (ket luan). KHONG doc lai tu dau -- item nay chi la 1 marker de khong ai quen, tro thang ve report do.

Tom tat co che that hom nay (da implement, dang chay dung):
- skillForStage(coding, decompose) CHI tra ve fgos-planning (entry-point default duy nhat) -- registry KHONG biet gi ve fgos-validating ca.
- fgos-planning tu quyet dinh khi nao hand-off thang sang fgos-validating (khong qua registry lan 2), dua tren "plan.md da approve chua".
- Duong quay lai fgos-routing de tai phan chi la FALLBACK ("ambiguous shaping->proving handoff only, fallback, not the normal path"), khong phai duong binh thuong.

## Vi sao CHUA can lam gi (ket luan cua chinh report goc, muc 8)

"Net: don't rename yet... only then does a rename reflect reality rather than assert it." -- report goc tu ket luan: KHONG generalize, KHONG rename fgos-routing bay gio, vi CHUA co domain thu 2 THAT nao tung di qua nhanh shaping/proving nay -- ap dung dung ky luat D9/D10/D12 da khoa cho fgos-coding-driving (khong tong quat hoa khi chua co bang chung domain-2 that).

## Item nay CHI lam 1 viec

Ghi nhan + gan lien ket, KHONG code, KHONG generalize, KHONG rename gi ca. Muc dich: khi co ai do (session tuong lai, hoac chinh nguoi dung) bat tay lam domain thu 2 that, item nay la diem vao de tim lai dung 2 gap that (muc 8, report goc):
1. skillForStage khong co entry cho fgos-validating -- can thiet ke lai cach registry bieu dien "1 stage co the tach lam nhieu skill tuy tin hieu phu", khong chi 1-stage-1-skill nhu hom nay.
2. Tin hieu "shape/children exist" can 1 cho dung trong registry hoac 1 co che tuong duong -- hien la prose hardcode trong fgos-planning, domain khac se phai tu viet lai tu dau neu logic shaping/proving khac coding.

## Khong thuoc scope item nay

- KHONG code gi ca -- item nay dong ngay khi ghi nhan xong, khong can qua executing that.
- KHONG lien quan tsk-1bl/tsk-2xt (2 item do o pha status hau-merge, item nay o pha stage, trong long decompose) -- 3 item hoan toan doc lap.
- KHONG lam lai phan tich cua report goc -- doc thang report do khi can chi tiet.

## Unresolved

- Khong co -- item nay tu dong "xong" khi ghi nhan xong, khong co gray area nao can hoi them.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5lp
old status: todo
kind: feature
deps: none
refs: plans/reports/internal-research-260804-1230-routing-coding-driving-domain-gap-plan-report.md
