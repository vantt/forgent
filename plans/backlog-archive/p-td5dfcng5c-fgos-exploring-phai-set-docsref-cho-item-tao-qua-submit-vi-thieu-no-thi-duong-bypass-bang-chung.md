---
id: p-td5dfcng5c
title: fgos-exploring phai set docsRef cho item tao qua submit, vi thieu no thi duong bypass bang chung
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

fgos-exploring phai set docsRef cho item tao qua submit, vi thieu no thi duong bypass bang chung D-ID cua HEAVY_RISK gate trong decompose khong bao gio fire duoc.

Trieu chung that (tsk-1opx, 2026-08-11): item risk=heavy, CONTEXT.md da viet day du voi bang '## Locked decisions' D1-D5, ca hai gate contextApprove va planApprove da auto-approve (level standard), the ma 'fgos decompose --verdict pass-through' van tra ve outcome 'need-human' va day item sang awaiting-human.

Nguyen nhan: decompose.mjs:540 goi readLockedContext(repoRoot, work.docsRef). Item tao qua 'fgos submit' khong co docsRef (submit khong nhan co nay). docsRef rong -> lockedContext rong -> extractLockedDecisionIds tra ve set rong -> citesRealEvidence = false (decompose.mjs:668-670, no doi lockedDecisionIds.size > 0) -> keywordRiskGate ban.

Diem chinh khong phai gate ban nham mot lan. La: voi MOI item risk=heavy tao qua submit, nhanh bypass bang cach trich D-ID la dead code -- khong the nao dat duoc, vi khong co gi gan docsRef. Nhanh nay duoc them boi tsk-wve D1 de thuong cho verdict co dan bang chung that; hien tai no chi hoat dong cho item tao bang 'fgos add --docs-ref'.

CLI da co san 'fgos edit --docs-ref', va mo ta cua chinh no noi dung ca nay ('e.g. one created via submit (which had no --docs-ref of its own)'). Nhung khong skill nao bao goi. fgos-exploring/SKILL.md buoc 3 chi huong dan --docs-ref luc 'fgos add' (tao moi).

De xuat: fgos-exploring sau khi ghi docs/history/<feature>/CONTEXT.md phai goi 'fgos edit <id> --docs-ref docs/history/<feature>/' neu item chua co docsRef.

Quan he voi tsk-60d: hai lo hong doc lap, PHAI sua ca hai thi bypass moi fire duoc. Lo hong nay: khong co duong dan nao de doc. tsk-60d: duong dan duoc doc lai tro vao working tree cua main checkout, trong khi CONTEXT.md duoc commit len nhanh fgw/<id>. Vi tsk-60d chua sua nen KHONG khang dinh duoc rang chi set docsRef la du -- o tsk-1opx gate cuoi cung di qua duoc la nho heavyRiskAlreadyConfirmed (co nguoi tra loi), khong phai nho citesRealEvidence.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-61j
old status: todo
kind: bug
deps: tsk-60d
refs: none
