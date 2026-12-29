---
id: ds-manamp7ukt
title: "Land queue: các nhánh chờ land được gom lại verify một lần rồi land khi xanh"
status: open
domain: coding
source:
  - p-cafuievjnm
created: 2026-12-29
---

discussion: open

# Land queue

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-29): đã khảo sát code, số đo và các thiết kế cũ; chưa chốt gì thêm ngoài D1. Domain: coding.
Đang chờ owner: Q1 (gom lô bằng quy trình hay xây hàng đợi trong code), câu hỏi `q-mdj7rl5apq`.
Thấy được: gom lô đã được làm tay sáu lần từ 25 đến 28/12 mà không cần công cụ mới, và gom lô chỉ có lợi khi verify ít đỏ.

## 2. Mục tiêu & đề bài

Giảm nghẽn verify và land: mỗi nhánh đang tự trả nguyên một lượt verify, và lượt verify của các lead bị nhốt xếp hàng sau
nhau vì máy có một suất gate. Số đo (27 đến 29/12, fg-server2, lấy từ dòng p-ly3lpnt4xk): 19 lượt verify tốn 14,1 giờ, 11
lượt đỏ, có lượt 40 đến 110 phút; cửa land chỉ 0,4 giờ cho 68 lần và đã xếp hàng từng lượt.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Suất nào gây xếp hàng | rõ (đọc code) | Suất `gate` của máy, `release.gate.ceiling` mặc định 1. Lượt verify qua ticket của lead lấy suất này, chung với release; lượt release nhường cho lượt verify đang chờ (`docs/platform/run-supervisor/spec.md`, "A ticketed pack verb uses the same seat"). Riêng phần test của một nhánh đã thôi giữ suất full-suite từ `4e50ad2a61` (26/12), và bản đang chạy trên fg-server có commit đó. Phiên không bị nhốt chạy verify trực tiếp thì không lấy suất `gate`. |
| 2 | Có cần cửa land mới không | rõ | Không. Một lô là một nhánh tích hợp, land bằng một lần `fgos land`. Từ 25 đến 28/12 đã có sáu lần: `integrate/lead-and-bottlenecks`, `land/batch-two`, `land/batch-three`, `project/batch-three`, `feat/combined-heads-and-land-fixes` (sáu nhánh), `integrate/261228-store-and-watcher`. |
| 3 | Đỏ nhiều thì gom có lợi không | rõ (phép tính) | Không. Nếu mỗi nhánh xanh độc lập với xác suất 42% (8/19, fg-server2), lô ba nhánh xanh khoảng 7%; với 90% thì khoảng 73%. Trên fg-server, 5 lượt dài từ 5 phút trở lên kể từ 26/12 thì 4 đỏ. Đây là lý do bằng số cho D1. |
| 4 | Có đủ nhánh chờ cùng lúc để gom không | chưa rõ | Từ 22/12, 24 trong 68 khoảng cách giữa hai lần land code trên main không quá 60 phút (37 không quá 90). Trên fg-server, 17 trong 58 lượt verify dài (từ 17/12) chồng giờ với lượt của commit khác. Cả hai chỉ là chỉ dấu: chúng không cho biết nhánh nào đang chờ. Chưa đo hàng chờ trên fg-server2. |
| 5 | Thiết kế cũ | rõ | Merge queue đã được chốt rồi rút: ds-4pnwlztwq7 SR-D2, SR-D3 bị SR-D7 thay (không vòng merge nào chạy trong code ngoài domain); dòng p-r3qqgwtcai là `wontfix`. ds-aj3jnoasai để ngỏ việc gom nhiều nhánh vào một ứng viên. Nghiên cứu thực hành: [research-merge-queue-practice.md](../ds-aj3jnoasai-merge-slot-hold-time/research-merge-queue-practice.md). |
| 6 | Quy trình hay công cụ | chờ owner, Q1 | Xem Q1 ở §5. |
| 7 | Ai chạy lô | chưa rõ, sau Q1 | Ticket verify của lead chỉ nhận worktree của chính plan đó (`own_plan_worktree`), và supervisor không land code. Phiên không bị nhốt gom được ngay; phiên bị nhốt cần thêm quyền, phải hỏi owner riêng. |
| 8 | Quy lỗi khi lô đỏ | giả định tạm | Đọc tên test đỏ và file mỗi nhánh đổi; chỉ rõ một nhánh thì bỏ nhánh đó, dựng lại lô và verify lại phần còn lại. Không chỉ rõ thì chia đôi. |
| 9 | Khi nào chốt lô, tối đa mấy nhánh | giả định tạm | Không chờ đủ lô: suất trống thì lấy các nhánh đang chờ. Bắt đầu tối đa 3 nhánh, tăng khi số đo cho phép. |
| 10 | Nhánh plan nằm trong lô | chưa rõ | Cửa land nhận ra plan từ tên nhánh (`land_plan`) để kiểm claim, consent và nhánh anh em; nhánh lô mang tên khác nên có thể lọt các bước đó. p-gvus42yym6 ghi một ca phase land qua nhánh phụ mà sổ không biết. Cần giải trước khi gom nhánh plan. |
| 11 | Chủ sở hữu | rõ | `fgos coding authority locate` trả `land` cho cửa land; quy trình gom là của coding-domain (SR-D7). Hướng A không cần component mới. |
| 12 | Hành động và thời điểm bị trộn (owner nêu, 2026-12-29) | đang bàn, chưa chốt | `verify` và `land` là hai hành động; "trước khi land", "trước release", "xong một unit" là thời điểm của cùng hành động `verify`, khác nhau ở mức độ. Code mới tách một nửa: `fgos coding verify --moment <tên>` và `verify.moments` có từ D-ADR0104, nhưng chỉ có một thời điểm, đặt tên là `land` (trùng tên hành động), còn release giữ danh sách riêng (`release.checks`, `fgos release check`) và unit chạy `fgos coding test run`. D-ADR0104 cố ý chưa đưa release và CI vào moments. Hệ quả ở đây: thứ cần gom là `verify`, không phải `land`. |
| 13 | Test khác gì verify | owner đồng ý (vòng 4), chưa thành D-ID | Test là một loại kiểm tra nằm trong verify, không phải hành động ngang hàng: `verify.moments.land` chạy plan-contract, authority, fmt, citations rồi mới tới `tests`, và `tests` gọi `fgos coding test run`. Ngoài chạy test, verify còn so đỏ với điểm rẽ nhánh và ghi bằng chứng theo tree. Unit thì chạy thẳng lệnh verify của nó, thường là `coding test run`. |
| 14 | `release check` chung hay riêng coding | rõ (đọc code) | Là verb chung, ở lớp nền (`packages/session-host/rust/src/release.rs`); công thức `release.checks` là dữ liệu của project. Nhưng có chỗ biết coding: `failing_tests` đọc dạng in của node và cargo, và `recipe_command` đặt `CARGO_TARGET_DIR`. `coding verify` gọi ngược phần so sánh (`mark_origins`) của file này. `release check` chỉ cấp cho lead, không còn là bước bắt buộc từ D-ADR0104; phát hành thật là `release run`, tự chạy `release.checks`. |
| 15 | Verify có là hành động chung cho mọi mảng không | owner đồng ý (vòng 5), chưa thành D-ID | Lõi (chạy danh sách kiểm tra của một thời điểm, so đỏ, ghi bằng chứng) ở lớp chung; mỗi mảng khai các kiểm tra của mình. Phạm vi rộng hơn việc gom lô và sửa D-ADR0104, nên đề nghị tách thành dòng backlog riêng; owner chưa trả lời đề nghị này. |

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Làm land queue sau, không phải ngay: trước hết hết đỏ giả (p-ytwruswjbk, p-dsitfzygc6) và mỗi worktree một thư mục build (p-7uqio5zlge). |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm merge queue; đồng ý mở dòng backlog và discussion.
- 2026-12-29, vòng 1 (shaper): khảo sát, ghi §3. Hỏi Q1.
- 2026-12-29, vòng 2: owner hỏi verify khác gì land, và nêu rằng cửa này nhập nhằng giữa hành động và thời điểm: khác thời điểm vẫn có thể là cùng một hành động, chỉ khác mức độ. Ghi thành §3 dòng 12.
- 2026-12-29, vòng 3: owner xác nhận cách hiểu ở §3 dòng 12 nhưng bảo khoan chốt; hỏi verify và test có cùng bản chất không, và release check là verb chung hay riêng coding. Ghi §3 dòng 13, 14. Sửa §3 dòng 1: release nhường verify, không phải ngược lại.
- 2026-12-29, vòng 4: owner đồng ý test là một phần của verify. Còn mở: verify có là hành động chung cho cả mảng không có code không.
- 2026-12-29, vòng 5: owner đồng ý verify là hành động chung cho mọi mảng; nhờ giải thích Q1.

### Q1

Gom lô bằng quy trình trên công cụ đã có, hay xây hàng đợi trong code? Câu hỏi: `q-mdj7rl5apq`. Khuyến nghị: quy trình.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
