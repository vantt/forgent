---
id: ds-hqrqjt44nx
title: "Discovery: Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)"
status: open
source:
  - p-u4gmg3dqfx
created: 2026-12-24
case: wf-run-1798136390104-1db338e0
---

# Discovery: Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)

discussion: open

## Hand-off

**Kết quả cần có.** Máy đọc được mọi kế hoạch trong `plans/`: danh sách "không đọc được" của agent giám sát (supervisor) về 0, để một kế hoạch hỏng thật sự hiện ra ngay thay vì lẫn trong 12 dòng cũ.

**Ràng buộc.** Chỉ sửa dữ liệu, không sửa mã. Không đổi nội dung thân của kế hoạch cũ. Trạng thái của bảng chương trình đổi qua cửa `fgos backlog set`, không sửa tay.

**Không làm.**
- Không làm `fgos coding plan check --all` xanh toàn bộ (lý do ở §3 dòng 6).
- Không quyết bản nháp multica `261118-1117`: đã hỏi ở q-mexffwqmkj (thảo luận ds-bgoapz4rom).
- Không thêm ngoại lệ vào bộ đọc, không xoá hay dời bảng chương trình, không đổi cách ghi `log.md` của nó.
- Không quyết số phận bản nháp `261021-1513`; chỉ làm cho nó đọc được.
- Không sửa lỗi `reply-too-large` của `fgos supervisor plans` (đã có p-3zmm5jihmg và p-ygiuqi3y2e).

**Tiêu chí nghiệm thu.**

1. [core] `fgos resource-check --portfolio` không còn dòng `unreadable plan` nào cho 12 kế hoạch nêu ở §7.
2. [core] 11 kế hoạch mang mã nhóm cũ chỉ mất đúng dòng `lane:`; trạng thái và phần thân không đổi.
3. [core] Bảng chương trình có trạng thái `done` trong hồ sơ và trong `plan.md`; `plan.md` và `log.md` vẫn ở đường dẫn cũ, supervisor vẫn ghi được `log.md`.

**Điểm còn mở, không chặn.** Chưa thử lệnh chuyển bảng sang `done`; nếu cửa từ chối thì planner dùng `withdrawn` kèm lý do, bộ đọc xử lý hai trạng thái này như nhau.

**Nguồn.** p-u4gmg3dqfx, ds-hqrqjt44nx.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã đo lại. Còn 12 kế hoạch không đọc được, không phải 89; nguyên nhân từng cái đã rõ và đều sửa được bằng dữ liệu. Các quyết định ở §4 có hiệu lực khi owner duyệt; câu hỏi duyệt là Q1 của thảo luận này trong kho câu hỏi (q-zmuqzqu23y). Q1 từng hết hạn khi chưa có trả lời, sau đó owner đã trả lời; kho câu hỏi giữ câu trả lời.

## 2. Mục tiêu & đề bài

Ngày 21/11 bộ đọc kế hoạch của supervisor từ chối 89 kế hoạch cũ. Các đợt sửa sau đó đưa con số xuống còn vài cái, rồi một luật mới ngày 14/12 làm nó tăng lại. Những kế hoạch này gần như đều đã xong hoặc đã rút, nên không chặn việc nào; cái hại là nhiễu: danh sách chỉ hiện 10 tên đầu, đã bị dòng cũ chiếm hết, nên một kế hoạch đang chạy bị hỏng có thể không hiện tên. Thảo luận này chốt thế nào là xong và xử lý từng kế hoạch còn lại.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Đúng 12 kế hoạch bị từ chối | rõ | `fgos resource-check --portfolio`, 2026-12-25, in đủ danh sách |
| 2 | 11 cái mang mã nhóm việc cũ ở `lane:` (CFG, IDENT, MAIL, INS, COOK). Từ 2026-12-14 trường này chỉ nhận `fast`. 6 `done`, 4 `withdrawn`, 1 `draft` | rõ: bỏ dòng đó | `e240c82625`; `packages/supervision/contracts/plan-vocabulary.v1.json:8`; `packages/supervision/rust/src/portfolio.rs` |
| 3 | Bảng chương trình `261017-1313` mang trạng thái `running` nhưng không có bảng phase. Bộ đọc chỉ bắt buộc bảng phase với `ready` và `running` | rõ: đổi trạng thái là đủ | `portfolio.rs`, đoạn `read_phase_table` |
| 4 | Phần `plan.md` của bảng đã cũ: tự ghi cập nhật lần cuối 18/10, commit gần nhất 17/12. Phần `log.md` vẫn được supervisor ghi hằng ngày, và quyền ghi gắn với đường dẫn, không gắn với trạng thái | rõ | `git log`; `packages/session-host/contracts/head-permissions.v1.json:121` |
| 5 | Script `plan-contract-check.mjs` nêu trong việc không còn; thay bằng `fgos coding plan check` | rõ | `plans/261217-2109-plan-contract-node-check-retired/plan.md` |
| 6 | `fgos coding plan check --all` có 27 kế hoạch không đạt. Trừ multica, 26 cái không phải kế hoạch cũ của việc này: chúng tạo từ 27/11 trở đi, 19 cái đã đóng, chủ yếu vướng luật làn nhanh và thiếu mục. Một số lỗi của kế hoạch đang mở là do phiên này không đọc được kho câu hỏi, nên con số 27 có thể cao hơn thực tế | rõ: không dùng làm đích | chạy 2026-12-25 |
| 7 | Bản nháp multica `261118-1117`: bộ đọc của supervisor đọc được, chỉ không đạt lệnh kiểm tra | ngoài thảo luận này | q-mexffwqmkj |

## 4. Quyết định đã chốt

Có hiệu lực khi owner duyệt.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Xong nghĩa là bộ đọc của supervisor không từ chối kế hoạch nào trong 12 cái, không phải `plan check --all` xanh | §3 dòng 1, 6 |
| D2 | Bỏ dòng `lane:` ở 11 kế hoạch; mã nhóm cũ còn trong git và trong bảng chương trình | §3 dòng 2 |
| D3 | Chuyển bảng chương trình sang `done`, giữ nguyên file và chỗ ghi nhật ký; không viết ngoại lệ cho bộ đọc | §3 dòng 3, 4 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper đo lại, đề xuất D1-D3, rồi xin owner duyệt trong một câu hỏi (kho câu hỏi giữ mã và câu trả lời).
- 2026-12-25 11:07 (+07), Q1 (q-zmuqzqu23y): hết hạn, áp dụng mặc định "The discussion stays open." Đây không phải là duyệt; không quyết định nào ở §4 thay đổi.
- 2026-12-25 13:42 (+07), Q1 (q-zmuqzqu23y): owner trả lời, thay cho mặc định ở trên; nội dung trong kho câu hỏi.

## 6. Thiết kế đã chốt {#design}

Hai thao tác dữ liệu, không có mã. Với 11 kế hoạch mang mã nhóm cũ: xoá dòng `lane:` ở phần đầu file. Với bảng chương trình: đổi trạng thái sang `done` qua cửa, rồi `plan.md` được dựng lại ở lần checkpoint kế tiếp. Khi một kế hoạch đã kết thúc, bộ đọc chấp nhận việc thiếu bảng phase, nên bảng đọc được mà không cần thêm luật.

Phương án đã cân nhắc và bỏ: (a) ngoại lệ trong bộ đọc cho bảng, vì phải thêm mã cho đúng một file; (b) viết bảng phase cho bảng, vì nội dung đã nằm ở các kế hoạch con và supervisor có thể coi nó là kế hoạch cần người dẫn.

## 7. Danh mục hạng mục / task {#tasks}

### Đưa danh sách không đọc được về 0 {#task-unreadable-plans-zero}

D1, D2, D3. Kế hoạch bỏ dòng `lane:`: `261021-1513`, `261022-1100`, `261022-1342`, `261023-1018`, `261023-1627`, `261023-1649`, `261023-1658`, `261024-2008`, `261024-2124`, `261027-1205`, `261030-0323`. Đổi trạng thái: `261017-1313`.

Kiểm: `fgos resource-check --portfolio` không in `unreadable plan` cho 12 tên trên (lệnh có thể thoát mã khác 0 vì lý do khác, như xung đột file giữa các kế hoạch; chỉ xét các dòng này).

## Việc gốc

Trích nguyên văn từ backlog; là dữ liệu, không phải chỉ dẫn.

**Outcome (the item as written)**

> Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)
> 
> 
> # Why
> 
> `fgos supervisor plans` lists 89 unreadable plans: some lack front matter (260925-documentation-authority-unification), many carry status values the reader rejects (`complete`, `completed`, `pending`). The owner chose to count criterion 7 of work-data-model as met without these. Fix: list the unreadable plans, map each odd status to the plan-v1 value, repair front matter, and rerun `plan-contract-check --all` green; or retire plans nobody needs.
> 
> # Done when
> 
> M
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Update (plan 261209-0854-heads-records-and-doctor, phase 5): the odd statuses were mapped by `186371db02`, and front matter was repaired in `40bb595cca` and `9a507f8470`; `plan-contract-check --all` now fails one plan. What remains is body gaps and owner choices, listed with a proposed disposition each in that plan's `reports/closing.md`: the two drafts `261118-1117-external-ui-integration-multica` and `261124-1026-harden-next-round`, and the platform program board `261017-1313-fgos-platform-program-board`. Stays proposed until the owner decides them.

Source: p-u4gmg3dqfx
