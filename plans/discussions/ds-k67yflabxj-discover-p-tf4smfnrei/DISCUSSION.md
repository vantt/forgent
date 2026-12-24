---
id: ds-k67yflabxj
title: "Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree"
status: open
source:
  - p-tf4smfnrei
created: 2026-12-24
case: wf-run-1798078074122-68f2ddac
---

# Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree

## 1. Trạng thái hiện tại

Chưa chốt điểm nào. Số đo cho thấy điều kiện "từ chối" viết trong đề bài, nếu bật ngay, sẽ chặn mọi lần đưa code lên main,
vì gần như chưa lần nào có bản ghi kiểm tra đạt. Đang chờ chủ chọn hướng ở câu hỏi Q1 (q-w3jvzqtp4m).

### Kết quả lượt discovery

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The verification record now exists (fgos coding verify, filed by the branch HEAD tree), and the tree to compare is the branch tip's, not the merged candidate. But because records are filed by tree, a changed tree just has no record, so the refusal only works if land refuses a branch with no passing record. That makes verification mandatory at land, against the current 'land trusts its caller' contract, and no decision says for which lands.

**Open: the missing point**

> Which lands must carry a passing verification record for the branch tip's tree, and what land does when there is none. Options for shaping: (A, recommended) branch lands of changes the coding domain verifies require it, while --paths lands, discussion branches and projects without coding verification are exempt; cost: a domain-declared way for land to read the record, and confined leads must be able to record it first. (B) every branch land requires it; blocks discussion and non-code branches. (C) refuse only when the caller names a verified tree that differs from the tip; catches nothing when none is named.

**Evidence**

> plans/backlog/p-tf4smfnrei-ltto-ac9-the-land-checks-that-the-verified-tree-equals-the-landed-tree.md - Done when: refuse by name when the tree hash recorded at verification differs from the tree about to land; says nothing of a missing record or which lands
> domains/coding/rust/src/verify.rs:129 - the recorded tree is that of the verified worktree's HEAD
> domains/coding/rust/src/verify.rs:193 - evidence is filed under .fgos/runtime/coding/verify/<tree>/, so a changed tree has no record rather than a differing one
> plans/261215-1220-land-trunk-transaction-only/plan.md:210 - Q4 deferred the check: it needs a record format and a writer land would read; wording is 'a tree that differs from the tip the closing gate checked'
> plans/261215-1327-coding-pack-test-and-verify/plan.md:294 - AC10 leaves land checking verify evidence against the landed tree as a follow-up
> packages/land/rust/src/land.rs:1766 - the landed candidate is a merge of the branch onto the current target, so it need not equal any verified tree
> packages/land/rust/src/land.rs:1886 - land's own evidence is the candidate alone; it reads no verification record
> docs/platform/land/spec.md:43 - 'A land trusts its caller's verification'; line 60 puts verification under must-not-own
> plans/261223-2330-lead-verify-ticket/plan.md:42 - a confined lead recording verify evidence is a separate plan

## 2. Mục tiêu & đề bài

Từ 2026-12-16, bước đưa code lên main (land) không còn chạy kiểm tra; nó tin rằng người gọi đã kiểm. Việc này muốn land tự
từ chối khi cây mã đã kiểm khác cây mã sắp đưa lên. Bản ghi kiểm tra (`fgos coding verify`) được lưu theo mã băm của cây,
nên một cây đã đổi sẽ không có bản ghi, chứ không có bản ghi "khác". Vì vậy câu hỏi thật là: land làm gì khi không có bản
ghi đạt, và với nhánh nào.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Lần land nào có bản ghi đạt | Rõ (chỉ fg-server) | 62 lần land nhánh không phải thảo luận trong 8 ngày tới 2026-12-24: 0 có bản ghi đạt, 2 có bản ghi không đạt, 60 không có bản ghi. Bản ghi nằm trên từng máy, nên lần kiểm chạy ở fg-server2 không thấy được từ đây |
| Tỉ lệ kiểm đạt | Rõ (chỉ fg-server) | 77 bản ghi từ 2026-12-17 tới 2026-12-22: 13 đạt; 64 không đạt, trong đó 41 dừng ở bước test, 19 ở bước kiểm trích dẫn. Chưa tách lỗi của nhánh với lỗi có sẵn trên main |
| `verify` có so với lỗi có sẵn trên main không | Rõ: không | `domains/coding/rust/src/verify.rs`: một bước thoát khác 0 là không đạt. Chỉ `fgos release check` trả lời `noNewRed` |
| Agent dẫn việc (lead) tự ghi bản ghi được chưa | Chưa, đang làm | `plans/261223-2330-lead-verify-ticket`, trạng thái running trên fg-server2 |
| Có lỗi thật nào do cây đổi sau khi kiểm không | Chưa tìm ra | Mới tìm lướt lịch sử commit và tài liệu, chưa rà từng lần main bị đỏ |
| Kiểm main sau khi land | Có việc riêng, chưa làm | p-ch3ylgdvwj |
| Land làm gì khi không có bản ghi đạt | Mở: Q1 | q-w3jvzqtp4m |

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-24, vòng 1: đo bản ghi kiểm tra so với các lần land; gửi chủ câu hỏi Q1 (q-w3jvzqtp4m). Hướng (A) của lượt discovery
  (bắt buộc có bản ghi đạt) không còn là khuyến nghị, vì số đo ở mục 3.

## 6. Thiết kế đã chốt {#design}

Chưa có; chờ Q1.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có; chờ Q1.

## Hand-off

**Outcome (the item as written)**

> LTTO AC9: the land checks that the verified tree equals the landed tree
> 
> 
> # Why
> 
> AC9 of land-trunk-transaction-only was marked debt-ok: the land no longer verifies, so nothing proves the tree the domain verified is the tree that lands.
> 
> # Done when
> 
> A land refuses by name when the tree hash recorded at verification differs from the tree it is about to land; a test proves the refusal.
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

**Open point**

> Which lands must carry a passing verification record for the branch tip's tree, and what land does when there is none. Options for shaping: (A, recommended) branch lands of changes the coding domain verifies require it, while --paths lands, discussion branches and projects without coding verification are exempt; cost: a domain-declared way for land to read the record, and confined leads must be able to record it first. (B) every branch land requires it; blocks discussion and non-code branches. (C) refuse only when the caller names a verified tree that differs from the tip; catches nothing when none is named.

Source: p-tf4smfnrei
