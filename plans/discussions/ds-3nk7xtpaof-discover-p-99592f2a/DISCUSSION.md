---
id: ds-3nk7xtpaof
title: "Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan"
status: paused
source:
  - p-99592f2a
created: 2026-12-24
case: wf-run-1798127338992-832aa8d4
---

# Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan

## 1. Trạng thái hiện tại

**Kết thúc (2026-12-27): tạm dừng, không còn gì mở.** Chủ chọn đóng việc p-99592f2a và không xây gì (D1, mục 4), vì cổng chống lặp mà việc này đòi sửa đã bị xoá và không chỗ nào đang chạy kế thừa lỗi đó. Quyết định này phủ cả thảo luận trùng ds-eydma2xjff. Không có thiết kế, không có kế hoạch. Muốn cho giới hạn hiện tại đếm lại khi có người can thiệp thì mở việc mới, vì đó là tính năng khác.

### Kết quả lượt discovery (trích nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's premise is gone. It asks to replace the role-derived proxy at anti-loop.mjs:88-93 with an explicit flag on the event, but the repository has no src/ tree; the last commit touching src/runner/anti-loop.mjs is c59e306753 (delete the Node Work store core, harden 5m). A name search of live code found no successor gate. Recommendation: retire the row as obsolete (decision 78: Work is deleted, not ported) instead of planning it.

**Open: the missing point**

> Whether any goal survives the deletion: (a, recommended) close p-99592f2a as obsolete; or (b) state a new behaviour, naming which current component needs a human-intervention signal and what it gates. The row names only the deleted gate, so (b) cannot be derived from the repository. Scope of the answer: this row only. With no answer, nothing should be built.

**Evidence**

> plans/backlog/p-99592f2a-anti-loop-suy-ra-co-nguoi-can-thiep-tu-su-kien.md:18 - done-when targets anti-loop.mjs:88-93 and the RUL29 gate
> docs/platform/runner/spec.md:60 - runner loop and pull door deleted under decision 78 (not ported); claim-port.mjs and its anti-loop leaves were to stay only until the Work test harness went
> git log -- src/runner/anti-loop.mjs src/runner/claim-port.mjs - newest commit is c59e306753 'delete the Node Work store core and fgos rebuild (harden 5m)'; src/ is absent from the repository root
> rg over packages, apps, test, scripts for human-intervention, since_last_human, max_visits, visits_since - no match
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:56 - RUL29 is still written as a current rule although its code is gone

## 2. Mục tiêu & đề bài

Cổng chống lặp cũ (`src/runner/anti-loop.mjs`) chặn một việc đã được giao chạy quá 3 lần, và đếm lại từ đầu khi có người can thiệp. Nó đoán "có người can thiệp" từ vai `human` cộng với `answer` hoặc `reason` trên sự kiện. Việc này đòi thay cách đoán đó bằng một dấu hiệu tường minh. Câu hỏi của thảo luận: sau khi cổng bị xoá, còn mục tiêu nào đáng giữ không.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Bằng chứng |
|---|---|---|
| Cổng cũ còn không | Rõ: không | `src/` không còn; commit cuối chạm file là `c59e306753` (2026-12-16, xoá lõi Work của Node) |
| Giới hạn lặp đang chạy có đoán theo vai người không | Rõ: không | `keeper::rounds` và `at_round_cap` (`packages/supervision/rust/src/keeper.rs`, `apps/fgos/src/wiring/supervision.rs`) đếm số lần keeper tự khởi động một bước của một việc; chạm trần thì báo `round-cap`. Tìm trong mã Rust của workflow, work-item, session-host, execution, questions và host: không chỗ nào suy ra can thiệp từ vai người |
| Giới hạn mới có tự đếm lại khi người can thiệp không | Rõ: không thấy; đây là hành vi khác, việc này không đòi | Như trên |
| RUL29 vẫn viết như luật hiện hành | Rõ: tài liệu lỗi thời, ngoài phạm vi thảo luận; đã có việc riêng p-2uy33tnyo7 | `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:56`, `docs/platform/runner/spec.md:93`, `:158-159`. Cần: gỡ hoặc đánh dấu đã bỏ mọi luật chỉ mô tả bộ chạy Work đã xoá |
| Thảo luận trùng ds-eydma2xjff (máy fg-server2, cùng việc) | Rõ: q-2quuz5b5iu phủ cả hai; đã báo giám sát (sự kiện 49bb7959a40a4257) | Nguyên nhân đã có việc p-cqzv55d2w6 |
| Q1: đóng việc hay giữ một mục tiêu mới | Rõ: đóng, không xây gì (D1) | q-2quuz5b5iu, chủ trả lời 2026-12-27 |

## 4. Quyết định đã chốt

| ID | Quyết định | Nguồn |
|---|---|---|
| D1 | Đóng p-99592f2a là không làm, không xây gì; dừng cả ds-3nk7xtpaof và ds-eydma2xjff. Lý do: cổng cần sửa đã bị xoá ở `c59e306753`, giới hạn đang chạy không đoán can thiệp theo vai người | Chủ, q-2quuz5b5iu, 2026-12-27 |

## 5. Q&A log

- 2026-12-24, vòng 1: shaper kiểm lại bằng chứng, hỏi chủ Q1 (q-2quuz5b5iu).
- 2026-12-26: kiểm lại trên main `d322518f1c` sau khi phần giám sát thay đổi; kết luận vòng 1 giữ nguyên (chỉ đọc mã, chưa chạy thử).
- 2026-12-27: chủ trả lời Q1: "Đóng việc, không xây gì".

## 6. Thiết kế đã chốt {#design}

Không có: D1 đóng việc, không xây gì.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Hand-off

**Tạm dừng, không giao cho planner.** D1 đóng việc p-99592f2a; không còn điểm mở. Phần dưới là nguyên văn việc và điểm mở ban đầu, giữ làm hồ sơ.

**Outcome (the item as written)**

> anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan
> 
> 
> # Why
> 
> anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan
> 
> # Done when
> 
> anti-loop.mjs:88-93 dung dieu kien vai la human VA co answer hoac reason lam dai dien cho cau hoi that su la co nguoi can thiep khong. Dai dien do chi dung khi gia tri human chi xuat hien o cho nguoi that su quyet dinh. STR46 lam human xuat hien o nhung canh ma nguoi chi go lenh con may moi la thu quyet dinh (park tu dong trong return va approve), va STR46 phai them mot gia tri vai thu tu (system) chi de tranh dai dien nay. Moi lan gan vai len nhieu canh hon thi dai dien lai suy thoai them. Viec can lam: thay dai dien bang mot dau hieu tuong minh tren chinh su kien (vi du mot co human-intervention) thay vi suy ra tu vai. CHAM RUL29 (cong chong-lap reset theo can thiep nguoi cuoi cung, per-item, executing-phase-only) nen phai co quyet dinh rieng, khong sua qua cua sau tu mot feature khac.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Whether any goal survives the deletion: (a, recommended) close p-99592f2a as obsolete; or (b) state a new behaviour, naming which current component needs a human-intervention signal and what it gates. The row names only the deleted gate, so (b) cannot be derived from the repository. Scope of the answer: this row only. With no answer, nothing should be built.

Source: p-99592f2a
