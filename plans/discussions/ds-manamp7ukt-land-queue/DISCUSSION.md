---
id: ds-manamp7ukt
title: "Verify nhanh: nâng cấp bộ chọn test"
status: settled
domain: coding
source:
  - p-ly3lpnt4xk
  - p-wml7z4k6zz
  - p-4kherrsc7g
  - p-tvljgdrmqy
  - p-cgys5qk6a2
created: 2026-12-29
planner: head:planner-ds-manamp7ukt
host: fg-server-sqs7es
---

discussion: open

# Verify nhanh: nâng cấp bộ chọn test

## Hand-off

- **Kết quả:** mỗi thời điểm verify chỉ chạy test có thể bị ảnh hưởng, chạy song song, có kết quả từng test; mọi project tự cấu hình được. Bỏ qua test đã chứng minh để sau, quyết bằng số đo (D21). Thiết kế: [§6](#design). Việc theo thứ tự: [§7](#tasks). Soát bộ chọn hiện tại: [§3](#audit).
- **Ràng buộc:** D2 đến D21 ở §4.
- **Không làm:** danh sách "Không làm" ở §6.
- **Tiêu chí nghiệm thu:** 17 tiêu chí ở §6.
- **Còn mở, giao planner:** đoạn "Còn mở" ở §6. Đã đối chiếu với bản fg-server2 land (`ffca8e6507`): [P13 đến P18](#peer). Chờ owner duyệt lại (Q4).
- **Domain:** coding. **Nguồn:** p-ly3lpnt4xk, p-wml7z4k6zz, p-4kherrsc7g, p-tvljgdrmqy, p-cgys5qk6a2.

## 1. Trạng thái hiện tại

Vòng 37 (2026-12-29, buổi tối). Trạng thái discussion: `open`. Owner đã bấm Approve (`q-xp6qpmus6a`) cho bản D2 đến D18 rồi dặn khoan chốt, rà việc của fg-server2 trước.
Việc rà đã xong; §6, §7 đã chỉnh theo bản họ land. **Chờ owner duyệt lại (Q4)** rồi mới đặt `settled`.
Discussion mở với tên "Land queue"; trọng tâm chuyển sang bộ chọn test từ vòng 7.

**Đợt của fg-server2** land lúc 22:35, `ffca8e6507`. Code trùng khớp bản đã soát ([soát lần bốn và lúc land](review-fg-server2-batch.md)). Còn theo dõi, không chặn thiết kế:

- Sau khi bản mới được kích hoạt, mỗi máy chạy một lần `fgos worktree targets --repoint`.
- Sau đó nhắc owner bật lại `mailbox.remote.bodyRef` trên fg-server (đang `false`; bản sửa `771a19934f` đã ở main). Ghi chú cũ của khoá: "owner 2026-11-08: on for all three machines; was off on 2026-12-29 for p-xetrmaxtj4".
- Plan 261229-1159 còn nợ tiêu chí 6 (số đo trước và sau).

**Việc kế tiếp của shaper**

1. Owner duyệt Q4: đặt `settled`, land, chuyển planner. Owner muốn sửa: sửa rồi hỏi lại bằng câu hỏi mới có hộp chọn (lời shaper ghi hộ không được tính).
2. Lịch hỏi thăm fg-server2 đã dừng. Địa chỉ: gửi `claude-i7q6@fg-server2`, nhận `head:shaper-ds-manamp7ukt`; thư cần bên kia làm gì thì kèm `--wake`.

Phiên này không merge main vào nhánh được: khi land bị `land-base-overlap` thì nhờ supervisor chạy `fgos run --sync origin/main`.

## 2. Mục tiêu & đề bài

Giảm nghẽn verify và land: mỗi nhánh đang tự trả nguyên một lượt verify, và lượt verify của các lead bị nhốt xếp hàng sau
nhau vì máy có một suất gate. Số đo (27 đến 29/12, fg-server2, lấy từ dòng p-ly3lpnt4xk): 19 lượt verify tốn 14,1 giờ, 11
lượt đỏ, có lượt 40 đến 110 phút; cửa land chỉ 0,4 giờ cho 68 lần và đã xếp hàng từng lượt.

Mở rộng (owner, vòng 6): câu hỏi thật là làm sao mỗi tầng (unit, phase, plan, main) chỉ verify vừa đủ, lỗi về đúng worker gây
ra nó, và gom khi có nhiều con cùng chờ một cha.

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
| 16 | Một chu trình ở mọi tầng | đề xuất, đang bàn | Phase vào plan đã chạy như vậy theo `fgos-coding-delivering`, "Bringing branches together": từng phase một; sync plan vào phase, giải xung đột ở phase, verify lại khi sync có thay đổi, rồi mới merge lên. Plan vào main: sync main, `fgos coding verify`, `fgos land`. Nhánh gộp chỉ là một nút cha nữa, con của nó là các nhánh plan. |
| 17 | Lỗi về đúng worker thế nào | đề xuất, đang bàn | Sửa luôn ở nhánh con, không sửa trên nhánh cha hay nhánh gộp. Merge từng con: con vừa sync mà đỏ thì con đó sửa (không nhất thiết là "thủ phạm": có thể do hai con ghép lại). Gộp nhiều con một lúc thì mất tính chất này, nên khi đỏ phải tìm: xung đột thì con vào sau; test đỏ thì đối chiếu file đổi, không rõ thì chia đôi. Con bị loại nhận log, sync cha mới rồi sửa trên nhánh của mình; các con khác đi tiếp. |
| 18 | Cha đổi khi con đang verify | owner đồng ý (vòng 7), chưa thành D-ID | Chỉ chạy lại những kiểm tra mà phần mới của cha chạm tới; chấp nhận rủi ro nhỏ là lọt lỗi tới lượt chạy toàn bộ lúc phát hành. Trùng hướng p-ly3lpnt4xk. Doctrine hiện nay là chạy lại hết. |
| 19 | Mức verify theo thời điểm, cấu hình được | owner đồng ý (vòng 7), chưa thành D-ID | Bảng ở cuối mục này. Hệ thống mới làm được một phần: `verify.moments` nhận tên thời điểm bất kỳ và danh sách kiểm tra của nó, nhưng project này chỉ khai `land`; unit và phase chạy thẳng `coding test run`, release đọc `release.checks`. |
| 20 | Vì sao bộ chọn test gần như vô dụng (owner nêu; đo trên fg-server, 145 lượt chọn lọc từ 20/12) | rõ | **(a) Rơi về "chạy hết" oan.** 54 lượt chọn cả 56 crate Rust. Dựng lại từ git: 27 lượt chỉ vì `Cargo.lock` đổi liên kết giữa các gói đã có, không thêm hay nâng gói nào; 14 lượt chỉ vì sửa file trong thư mục không có crate (`packages/component-authority`, `domains/council`, `domains/marketing`); 8 lượt có thêm, bớt gói; 5 lượt chưa giải thích được. **(b) Đơn vị chọn quá to.** Chọn theo crate và mọi crate phụ thuộc: sửa `fgos-process` kéo 41/56 crate, `fgos-git` 27. Lượt thu hẹp được vẫn chạy 26 crate (p50). Mô phỏng bỏ hết nguyên nhân (a) trên 47 lượt: vẫn 39/56 crate (p50), nên sửa (a) một mình gần như không đủ. **(c) Luôn tính từ gốc nhánh.** Mỗi lượt so với điểm rẽ nhánh, nên phần đã xanh ở unit, phase lại chạy lại ở tầng trên. Phần Node cũng chọn 74% số file (p50); bản đồ phụ thuộc ghi từ 11/12, chưa làm mới (p-tvljgdrmqy). |
| 21 | Thực hành bên ngoài | rõ | Linux: nhiều tầng cây của maintainer, linux-next ghép thử trước ([kernel docs](https://docs.kernel.org/process/2.Process.html)). Trunk: lô đỏ thì chia đôi, chỉ loại PR gây lỗi, PR tốt vẫn vào; gợi ý bắt đầu lô 4, chờ 5 phút ([docs](https://docs.trunk.io/merge-queue/optimizations/batching)). GitHub: loại PR khi check đỏ hoặc xung đột, ghi lý do lên PR. Google: trước khi vào chỉ chạy test nhanh, ổn định; sau đó chạy rộng, chia lô để tìm thủ phạm, rollback; bản release chạy lớn nhất ([SWE book ch. 23](https://abseil.io/resources/swe-book/html/ch23.html)). Zuul, Uber: xem nghiên cứu ở dòng 5 (trang Zuul không mở được hôm nay). |
| 22 | Hướng khoanh vùng | đề xuất, đang bàn | (1) Nhớ kết quả: một kiểm tra đã xanh với đúng những đầu vào nó dùng thì không chạy lại ở tầng trên; đầu vào đổi mới chạy lại. Giải cả (c) và dòng 18. (2) Chia nhỏ hơn crate: theo từng file test, dựa trên bản đồ ghi file nào test thật sự dùng, như phần Node đang làm. (3) Sửa hai chỗ "chạy hết" oan. (4) Lượt chạy toàn bộ lúc phát hành giữ nguyên để bắt phần sót và đo bộ chọn bỏ sót bao nhiêu. Chưa kiểm: test nào đọc file ngoài crate của nó, phụ thuộc máy hay mạng; các test này không nhớ kết quả an toàn được. |
| 23 | Mốc xanh là mốc của cái gì | owner đồng ý trọng tâm "nhớ kết quả đã xanh" (vòng 8); chi tiết đang bàn | Đề xuất: mốc riêng cho từng kiểm tra (từng file test), gồm nội dung các file nó dùng, công cụ và cấu hình; không phải một mốc chung cho cả nhánh. Lý do: (1) 99 xanh 1 đỏ thì mốc chung không tiến, mốc riêng giữ được 99; (2) sau khi sync cha, một test có đầu vào giống hệt lần xanh ở con hoặc ở cha thì bỏ qua, chỉ test bị cả hai bên chạm mới chắc chắn phải chạy lại. Hôm nay bằng chứng verify ghi theo cả cây code (`.fgos/runtime/coding/verify/<tree>/`) và chưa có gì đọc lại nó (plan 261226-1243). Chỉ nhận mốc do harness ghi, không nhận lời worker. |
| 24 | Một mốc xanh ghi những gì | đề xuất, đang bàn | **Để đối chiếu:** (1) kiểm tra nào: tên file test hoặc tên kiểm tra, và lệnh đúng từng chữ; (2) các file nó dùng và dấu nội dung (hash) từng file, gồm chính file test, code nó gọi, dữ liệu nó đọc, và danh sách file của thư mục nó duyệt; (3) môi trường: phiên bản công cụ, hệ điều hành, cấu hình và biến môi trường có ảnh hưởng. **Để tin và tra cứu:** kết quả, số test thật sự chạy (0 thì không tính xanh), có phải chạy lại mới xanh không, thời gian, commit, máy, harness ghi. Chỉ mốc xanh mới cho bỏ qua; đỏ và chập chờn thì luôn chạy lại. Đã có: bằng chứng verify ghi tree, merge base, dấu của danh sách kiểm tra và chính sách test, lệnh, kết quả, thời gian từng kiểm tra; bản đồ `test-deps.json` ghi file mỗi test Node dùng. Còn thiếu: kết quả theo từng file test, hash đầu vào từng test, môi trường, và toàn bộ phần này cho test Rust. |
| 25 | Bảng ghi có phình không | rõ (đo và ước tính), cách lưu đang bàn | Đo trên fg-server: bản đồ hiện có ghi 507 file test Node, 5,3 MB (nén 0,5 MB); một test dùng 91 file (p50), 1.858 (p90), 23.885 (nhiều nhất); 20.063 trong 40.582 đường dẫn nằm dưới `.fgos`, phần lớn khả năng là rác lúc chạy. Cách lưu đề xuất: danh sách file ghi một lần, dùng chung khi giống nhau; mỗi mốc chỉ giữ một dấu gộp, khoảng 200 byte. Ước tính trần: khoảng 700 file test (175 Node, 527 Rust) nhân 16 lượt một ngày là 2 đến 3 MB một ngày, giữ 14 ngày là 30 đến 45 MB. Chỉ là cache: để trong `.fgos/runtime`, không vào git hay kho sự kiện, tự xoá theo tuổi, mất thì chỉ phải chạy lại. Chưa đo danh sách của test Rust. |
| 26 | Nhớ kết quả xanh bỏ qua được bao nhiêu test Rust | rõ (mô phỏng trên fg-server, từ 20/12) | Phát lại 82 commit khác nhau, 34.186 lượt file test Rust, khoá theo nội dung crate và các crate nó phụ thuộc. 46% lượt đã từng chạy với đúng đầu vào đó; nếu các test khó theo dõi luôn chạy lại thì còn 25%. Nếu chỉ tính lượt mà cả phần cargo xanh: 19% và 12%, nên phải ghi theo từng test. Giới hạn: giả định lần trước xanh; không tính gói ngoài trong `Cargo.lock`; dùng đồ thị crate hôm nay; đếm theo file, không theo thời gian; không bớt thời gian biên dịch. Lần tính đầu ra 67% là quá lạc quan (gồm chạy lại cùng commit và test không được chọn). |
| 27 | Theo dõi được test Rust tới đâu | rõ một phần | Quét chữ trong 525 file test: 264 không thấy dấu hiệu gọi chương trình khác, đọc file của checkout hay mở socket, nên đầu vào biên dịch có thể đủ; 261 còn lại cần theo dõi lúc chạy hoặc luôn chạy lại. Quét chữ không thấy được hàm phụ dùng chung. Chưa đo chi phí theo dõi lúc chạy. |
| 28 | Lưu thế nào để không nghẽn đĩa | đề xuất, đang bàn | Đo trên ổ thật, máy rảnh, file đã nằm sẵn trong bộ nhớ, 31.000 mốc có sẵn, mỗi lượt đọc 700 và ghi 700. SQLite một giao dịch: đọc 3 ms, ghi 9 ms, 3,3 MB. File nối đuôi: đọc hết 8 ms, ghi 22 ms, 0,1 MB. Mỗi mốc một file: đọc 6 ms, ghi 17 ms, nhưng 2,9 giây nếu ép xuống đĩa từng file. Đề xuất: một file SQLite trên máy, gom ghi một lần cuối mỗi lượt; dấu nội dung lấy từ git (`git ls-tree`, 0,02 giây cho 17.806 file), không đọc lại file. Tham khảo: [Bazel](https://bazel.build/remote/caching) tách bảng kết quả khỏi kho nội dung; [Nx](https://nx.dev/docs/concepts/how-caching-works) chỉ dùng hash của đầu vào, không chép đầu vào. |
| 29 | Bước đầu an toàn | owner đồng ý đo trước (vòng 11), chưa thành D-ID | Chạy thử chỉ ghi: vẫn chạy đủ test, ghi mốc và dự đoán test nào đáng lẽ bỏ qua, rồi so với kết quả thật. Bật bỏ qua khi số dự đoán sai chấp nhận được. |
| 30 | Nhiều agent cùng test, cùng ghi | rõ (đo), cách làm đề xuất | Đo trên ổ thật, SQLite chế độ WAL, mỗi lượt ghi 700 mốc trong một giao dịch: 5 lượt ghi cùng lúc chờ nhiều nhất 0,1 giây; 20 lượt chờ nhiều nhất 1,3 giây, không lỗi, không mất dòng; 20 lượt ghi trùng khoá chỉ thành 700 dòng; lượt đọc cùng lúc chậm nhất 7 ms; tiến trình bị giết giữa chừng không để lại dòng dở, file còn nguyên vẹn. Cách làm: chạy test không giữ khoá, chỉ khoá lúc ghi cuối lượt; ghi không được thì bỏ mốc, không làm test đỏ. Harness ghi, không phải agent: agent bị nhốt không ghi được vào main checkout, và không được tự khai xanh; đường ghi từ trong sandbox ra chưa thiết kế. Mỗi máy một file. |
| 31 | Có phải tool mới, và có xung đột với bộ chạy test từng ngôn ngữ không | rõ (đọc code, tài liệu), cách làm đề xuất | Không tool mới, không thay bộ chạy test: thêm vào `fgos coding test run`, đứng trước (chọn test) và sau (đọc kết quả, ghi mốc). Code đã có cổng theo ngôn ngữ (`Toolchain`, `domains/coding/rust/src/test/toolchain.rs`), mới có Rust và Node; Go, Python chưa có. Rust chạy được bằng `cargo test` hoặc nextest (báo cáo JUnit, `verify.tests.rust.results`); project này chưa khai nextest. Ngôn ngữ đã có bộ nhớ riêng thì dùng của nó: [Go](https://pkg.go.dev/cmd/go) tự nhớ gói test xanh theo binary, cờ, file và biến môi trường test đọc; Python có [pytest-testmon](https://pypi.org/project/pytest-testmon), chọn test theo code đã chạy, không tự thấy file dữ liệu. nextest có [chạy lại test đỏ](https://nexte.st/docs/features/record-replay-rerun/rerun/), còn thử nghiệm; chưa thấy nó nhớ theo nội dung. Ngôn ngữ chưa có adapter hoặc bộ chạy không báo kết quả từng test: luôn chạy đủ. Chạy thẳng `cargo test` vẫn được, chỉ là không ghi mốc. |
| 32 | Harness làm gì, project cấu hình gì | owner nêu (vòng 13), chưa thành D-ID | Bộ nối ngôn ngữ do harness làm; mọi chi tiết do project cấu hình. Ranh giới cụ thể ở §6. |
| 33 | Biên dịch hay chạy test tốn hơn | rõ trên fg-server; fg-server2 chưa tách được | 12 log verify và release gần đây trên fg-server: bước biên dịch dài nhất mỗi log 1 đến 9 phút, còn tổng thời gian các file test 26 đến 41 phút (có thể gồm lượt chạy lại). 105 lượt cargo dài hơn 5 phút dùng 1,5 trong 24 lõi (p50). Một log release: 228 file chạy test, tổng 33 phút, file lâu nhất 143 giây, 14 file lâu nhất chiếm 58%. Nguyên nhân: `cargo test` chạy lần lượt từng file. Con số 25 phút biên dịch trong 76 phút là của một lượt trên fg-server2. Lần đo 18/12 thấy ngược lại (chạy test chỉ 100 đến 200 giây); chưa rõ vì sao khác. |
| 34 | Chạy nhiều file test cùng lúc (nextest) | đề xuất, đã mở `p-4kherrsc7g` | Code đã nhận nextest qua cấu hình (`1a1f98fdb0`), project chưa bật; bản bàn giao 28/12 đã đề xuất nhưng chưa ai làm. Tính lý thuyết từ 33 phút trên: 4 file cùng lúc khoảng 8 phút, 8 file khoảng 4 phút, nếu không tranh máy. nextest tự công bố nhanh 1,4 đến 3,4 lần ([số đo của họ](https://nexte.st/docs/benchmarks/)). Rủi ro: test dùng chung trạng thái hoặc có hạn giờ cứng sẽ đỏ. |
| 35 | Giảm biên dịch | đang bàn | (a) Bộ nhớ biên dịch sccache đã có, đang tắt: thư mục mới giảm 45% CPU và thời gian; nhưng sửa rồi biên dịch lại tốn thêm 77% CPU. Hợp với verify trên thư mục mới, không hợp với worker đang sửa. Hiện chỉ là một công tắc cho cả máy, chưa chọn được theo thời điểm; p-5bfotvajc3 đo cách chỉ nhớ thư viện ngoài. (b) Mỗi worktree một thư mục build (p-7uqio5zlge) tránh nhặt nhầm, nhưng thư mục mới phải biên dịch từ đầu: 3 đến 8 phút, 14 GB mỗi thư mục (đo ở plan 261229-1159, máy tải cao). Vì vậy (a) nên đi cùng (b). (c) Mốc xanh tính từ mã nguồn, nên file test nào đã xanh hết thì không cần biên dịch file đó. Sửa ý ở vòng 13 rằng bộ nhớ không giảm biên dịch. |
| 36 | Con số còn viết cứng | rõ (đọc code) | Trong `domains/coding/rust/src/test/`: 3 suất biên dịch, chờ suất 600 giây, "lượt nặng" từ 100 file Node hoặc 6 crate, chạy lại tối đa 10 file đỏ, hoãn test Node nặng từ 20 giây CPU, bộ nhớ sccache 10 GB. Chỉ có bộ nối Rust và Node. `failing_tests` (`packages/session-host/rust/src/release.rs`) chỉ hiểu dạng in của Node và cargo. `verify.compileCache` chỉ đặt được ở cấp máy, không theo project hay thời điểm. |
| 37 | Ba lớp cấu hình | đề xuất, đang bàn | Dùng cơ chế có sẵn (`docs/platform/config/spec.md`): chuẩn, rồi máy, rồi project đè lên. **Project** quyết định cách verify của nó. **Máy** quyết định trần tài nguyên, vì nhiều project dùng chung máy và file project ai land được cũng sửa được (spec mục 3); project chỉ được xin ít hơn trần. **Harness** giữ D7. Project không khai gì vẫn chạy được bằng mặc định theo ngôn ngữ. |
| 38 | Ngôn ngữ chưa có bộ nối | đề xuất, đang bàn | Một bộ nối chung, khai bằng cấu hình: file nào là test, lệnh chạy, báo cáo JUnit nằm đâu. Đủ để chạy đúng và ghi kết quả; chưa theo dõi đầu vào nên không bỏ qua test nào, trừ khi project khai rõ đầu vào. Làm khi có project thật cần. |
| 39 | Tên độ rộng: `scope`, và đặt ở đâu | owner gợi ý tên (vòng 16) và nhắc cấu trúc cũ (vòng 17) | `own`, `affected`, `all`, là cờ của lệnh test trong `verify.checks`, không phải khoá của `verify.moments`. Bản nháp vòng 15 đã đổi `moments` từ danh sách nhóm sang bảng khoá mà không nêu ra; đã bỏ, vì cấu trúc cũ đủ dùng và `docWriterDoor` dùng chung bộ đọc (`packages/config/rust/src/ladder.rs`). Vướng một chỗ: biến `FGOS_VERIFY_SCOPE` (có từ 26/12, giá trị `unit`, `branch`) thật ra nói thời điểm. Khi làm việc 3, đổi nó thành tên theo thời điểm và chuyển hết chỗ dùng: `verify_contract.rs`, `cli.rs`, `verify.rs`, `unit_run_host/verify.rs`. Chưa kiểm project ngoài repo này có đọc biến đó không. |
| 40 | Đây là bộ chọn, không phải bộ nhớ | owner nêu (vòng 19), shaper đồng ý; cách ghi đang bàn | Chức năng là chọn test nào phải chạy; mốc xanh chỉ là dữ liệu bộ chọn đọc. Nên mở rộng bộ chọn đang có (`domains/coding/rust/src/test/select.rs`), không lập khái niệm riêng: bỏ cả `memory` và `resultCache`. Thêm một giá trị cho `scope`: `unproven`, tức test bị ảnh hưởng trừ đi test đã xanh với đúng đầu vào hiện tại; kho trống thì bằng `affected`. Mốc xanh luôn được ghi, không cần công tắc. Trong 7 ngày đo, các thời điểm vẫn dùng `affected`, bộ chọn chỉ báo `unproven` sẽ bỏ những gì. |
| 41 | Tên các thời điểm | rõ, D15 | `land` hôm nay là: verify một nhánh đã xong, ngay trước khi đưa nó vào main. Tên trùng với hành động land. Đề xuất đặt theo thời điểm thật: `after-unit`, `after-phase`, `before-land`, `before-release`. Lưu ý: `docWriterDoor.moments` cũng đặt tên theo hành động (`write`, `commit`). Đổi tên thì phải sửa mặc định `--moment`, gói mặc định, tài liệu và cấu hình project đã khai `land`; chưa kiểm các project khác. |
| 42 | Tên thú vị hơn | đã bỏ (vòng 23): owner thấy khó hiểu | Owner hiểu bộ tên ở dòng 41 nhưng thấy đọc chưa đã. Ba bộ đưa ra: lò rèn `spark`, `weld`, `temper`, `hallmark` (đề xuất, hợp tên Forgent); dòng nước `spring`, `stream`, `river`, `sea`; phóng tên lửa `bench`, `stack`, `countdown`, `liftoff`. |

### Đối chiếu với việc fg-server2 đang làm (vòng 28) {#peer}

P1 đến P12 viết khi nhánh `batch/verify-land-unblock` chưa land. P13 đến P18 đối chiếu với bản đã land, `ffca8e6507` (vòng 37), và thắng khi khác nhau.

| # | Điểm | Trạng thái | Ghi chú |
|---|---|---|---|
| P1 | Thước đo: bin cung cấp công cụ, config quyết định cách triển khai, doctrine chứa hướng dẫn | owner nêu (vòng 28) | Mọi phần của thiết kế, và của việc bên kia, xét theo thước này. |
| P2 | Kết quả test đi theo chuẩn JUnit | owner nêu (vòng 28), shaper đồng ý; chi tiết đề xuất | Bộ nối mỗi ngôn ngữ giao file JUnit; lớp chung chỉ đọc file đó, không dò chữ trong log. Node 24 có sẵn `--test-reporter=junit` (thử thật: có đường dẫn file, `skipped`; file hỏng lúc nạp thành một testcase mang tên file). nextest có JUnit, test chập chờn là `flakyFailure`, suite là tên binary ([tài liệu](https://nexte.st/docs/machine-readable/junit/)). `cargo test` không có tuỳ chọn JUnit trong trợ giúp của nó: cần nextest hoặc bộ nối tự chuyển. JUnit không có đặc tả chính thức, nên bên đọc phải bỏ qua phần lạ. Không chứa: đầu vào của test, lỗi biên dịch, doctest; các phần này bộ nối ghi riêng. |
| P3 | Bộ đọc JUnit hiện có còn thiếu | rõ (đọc code) | `domains/coding/rust/src/test/junit.rs` chỉ lấy số lượng và tên test đỏ; bỏ suite, file, thời gian, `flakyFailure`. |
| P4 | Lớp chung biết chữ của Cargo | cần chỉnh, việc của ta | `failing_tests` và `has_unnamed_failure` ở `packages/session-host/rust/src/release.rs`; câu `check failure without test names:` viết cứng ở cả Rust và `scripts/run-tests.mjs`. P2 thay cho cả hai. |
| P5 | Mặc định `CARGO_TARGET_DIR` ở hai nơi | cần chỉnh, việc của ta | `fgos_convention::build_dir_env_names` và `cache_env` của bộ nối Rust. |
| P6 | Tiêu chí 9 của ta | sẽ thu nhỏ | Họ đã thu hẹp lượt chạy lại và giữ thư viện đã biên dịch. Còn: chỉ chạy ngôn ngữ có test đỏ; test chập chờn không làm đổ lỗi oan. |
| P7 | Dòng `p-ly3lpnt4xk` | chờ họ | Plan 261229-1515 cần `keepOpen`, nếu không dòng này bị đóng khi plan xong. |
| P8 | Bên kia nhận cả năm lỗi R1 đến R5 của [bản soát](review-fg-server2-batch.md) và nói đã sửa | chờ kiểm | Các commit dcd9813c99, 7e83a3ab50, 6d826e0b6f, 0dfa89a905, e40bb71fa1 chưa đẩy lên; soát lại khi có. Họ dự kiến land 21:00 đến 21:30. |
| P9 | Bài học từ phase 7 (nhớ kết quả, đã gỡ) | đưa vào thiết kế | (a) Tính lại lựa chọn ở HEAD mới, gồm test main vừa thêm và crate phụ thuộc; đường dẫn không xếp được thì chạy. (b) Kiểm tra có dùng `{base}`: kết quả xanh với base hẹp không dùng được cho base rộng, nên `{base}` là một đầu vào của dấu. (c) Dấu gồm môi trường và bản fgOS, không đòi project phải có `rustc` hay `node`; chỉ lấy từ lượt chạy thật, không lấy từ lượt đã được bỏ qua. (d) Kho kết quả chỉ ghi thêm: verify lại cùng commit không được ghi đè. |
| P10 | Điều phải giữ khi chuyển sang JUnit | đưa vào thiết kế | Lỗi biên dịch, binary chết vì tín hiệu, guard của `run-tests`, runner chết hoặc thiếu file báo cáo: không có XML nên luôn là đỏ chưa đủ tên, không bao giờ là đỏ sẵn của main. Số đỏ lớn hơn số tên, hoặc danh sách bị cắt: cũng vậy. Kiểm tra không phải bộ chạy test: mặc định như vậy, và cần đường báo cáo thay cho dòng chữ trong log. Tên test phải kèm bộ công cụ, crate hoặc file. Lượt ở điểm rẽ nhánh không dùng thư mục build của nhánh. |
| P11 | Khi nào dựng | đưa vào thiết kế | Trên main sau khi đợt của họ land, vì `release.rs` đổi nhiều. |
| P12 | Thiết kế cho mọi project, không chỉ project Rust | owner nêu (vòng 33); cách làm bên dưới là đề xuất | (a) Lõi (chọn, dấu, kho kết quả, so đỏ, bằng chứng) không biết tên ngôn ngữ nào; hiện chưa đạt ([A12](#audit), P4, P5). (b) Bộ nối giao cho lõi bốn thứ: danh sách test, đầu vào của từng test, cách chạy một nhóm test, file JUnit; không biết đầu vào thì nói rõ và test đó luôn chạy. (c) Bộ nối chung khai bằng cấu hình (§3 dòng 38) vào đợt này thay vì để sau, để project chưa có bộ nối riêng vẫn verify được. (d) nextest, sccache, file `.d`, `Cargo.lock` là việc của bộ nối Rust, không phải của lõi; tiêu chí 2, 12, 14 ghi rõ như vậy. (e) Thêm tiêu chí: một project mẫu không có Rust và Node chạy được verify, có kết quả từng test, chỉ bằng cấu hình. |

| P13 | Mỗi worktree một thư mục build | đã có trên main (plan 261229-1159) | Điều kiện này của D1 và của phần bỏ qua sau này đã đạt trong code; p-7uqio5zlge chưa đóng. Có hiệu lực sau khi kích hoạt bản mới và chạy `--repoint`. Hệ quả: thư mục mới phải biên dịch từ đầu, nên sccache (D18) có ích hơn trước. |
| P14 | Chạy lại ở điểm rẽ nhánh | phần lớn đã xong (plan 261229-1515) | Chỉ test các crate mà nhánh đã chọn, trong thư mục build giữ lại thư viện; đỏ chưa đủ tên thì không chạy lại; lượt chạy lại không xoá được đỏ của guard (N1, N4). Thay A10, P6, P7. Còn của ta: chỉ chạy ngôn ngữ có test đỏ; test chập chờn không làm đổ lỗi oan. |
| P15 | Bộ chọn (A1 đến A9, A11 đến A13) | không đổi | Họ không sửa phần chọn test. Chọn sót (A1) vẫn còn, nên việc 1 giữ nguyên và vẫn làm đầu tiên. |
| P16 | Lớp chung biết chữ của Cargo và Node (P4) | vẫn còn | Câu `check failure without test names:` nay là hằng số ở Rust và một bản ở `scripts/run-tests.mjs`. JUnit thay cả hai. |
| P17 | Hai lượt verify cùng lúc | cho phép bằng config, mặc định vẫn 1 (`release.gate.ceiling`) | Trần số test cùng lúc phải tính chung cả máy, không tính riêng từng lượt verify. |
| P18 | Test có hạn giờ cứng đỏ khi máy tải cao | có ca thật | Họ land với `eight_writers` đỏ (hạn 1 giây mỗi lần ghi), owner cho qua. Chạy song song sẽ làm loại này đỏ nhiều hơn: tìm và xử lý trước khi bật. |

### Ý kiến cố vấn Fable và cách xử lý (vòng 34) {#advisor}

Cố vấn chỉ đọc, làm việc độc lập. Kết luận của nó: giữ phần ghi kết quả từng test, một verify, bằng chứng trung thực; chưa duyệt phần bỏ qua test.

| # | Điểm | Shaper kiểm | Xử lý |
|---|---|---|---|
| F1 | Danh sách đầu vào của một test dùng chung cho mọi nhánh, lượt ghi sau thay lượt trước. Nhánh A cho test đọc thêm file Z, nhánh B cũ chạy lại và ghi danh sách không có Z; sau đó A chỉ sửa Z thì test bị bỏ qua: xanh giả | đúng: `merge_recorded` ghi vào bản đồ của main checkout, `depmap::merge` thay cả danh sách | nhận: mỗi kết quả xanh giữ danh sách đầu vào của chính lượt đó |
| F2 | Dấu lấy từ git không thấy file đang sửa dở, trong khi unit chạy trên cây chưa commit | đúng: `collect_changed` có tính file chưa commit; §6 nói dấu lấy từ git | nhận: file đang sửa thì băm nội dung thật |
| F3 | Đầu vào ngoài git: bản `fgos` đang chạy, cấu hình máy, `node_modules`, bộ chạy test thật sự được dùng; file chưa tồn tại lúc ghi | đúng một phần: `environment_fingerprint` chỉ có hệ điều hành, kiến trúc, rustc, node; phần còn lại là suy luận | nhận: bộ nối khai các đầu vào này, không khai được thì test luôn chạy |
| F4 | Test chập chờn mà lần này xanh ngay vẫn thành mốc; `flakyFailure` của nextest bị đọc là xanh | đúng: `junit.rs` chỉ coi `failure` và `error` là đỏ | nhận: dấu nào từng đỏ thì không được bỏ qua |
| F5 | Chạy song song lợi hơn bỏ qua nhiều. 33 phút test, 4 đến 8 file cùng lúc còn khoảng 4 đến 8 phút; bỏ qua 25 đến 46% của phần đó chỉ bớt 1 đến 4 phút, không bớt biên dịch | phép tính đúng theo số ở §3 dòng 26, 33, 34; là lý thuyết, chưa đo nextest | nhận: đề xuất đổi thứ tự, chờ owner (Q3) |
| F6 | "7 ngày không đoán sai" không có nghĩa nếu không nói bao nhiêu lần chạy lại; tuần đó có thể không đổi công cụ; không đo được test bị coi là không ảnh hưởng | đồng ý, lập luận | nhận: thay bằng số lần kiểm tối thiểu, luôn chạy lại một phần test đáng lẽ bỏ qua, so với lượt chạy toàn bộ hằng ngày, sai là tự tắt |
| F7 | Hợp đồng bộ nối: bắt buộc liệt kê test và chạy ra JUnit; tuỳ chọn đầu vào và phạm vi ảnh hưởng. Thiếu phần nào thì chạy nhiều hơn | khớp A12, P12; `Reached.rust` và `require_tests` nêu tên Cargo | nhận, thay (b) của P12; bộ nối chung thuộc việc 2 |
| F8 | JUnit: định danh gồm bộ nối, suite, classname, tên; so với danh sách lấy trước khi chạy, thiếu là không xanh; mã thoát khác 0 mà XML toàn xanh là đỏ không tên; bị bỏ qua hay 0 test không là xanh | bổ sung cho P2, P10 | nhận |
| F9 | N1 vẫn còn | đúng, cả trên `0b02fab5cf` | đưa vào việc đầu tiên nếu họ chưa sửa |
| F10 | Tiêu chí 1, 3, 6, 7, 10, 11, 12, 14 cần viết lại cho kiểm được; `own` chưa định nghĩa | đồng ý | nhận, sửa khi viết lại §6 |
| F11 | sccache là việc riêng của Rust, xây thừa | đúng là việc của bộ nối Rust | giữ theo D18 của owner, chuyển sang bộ nối Rust |
| F12 | Rủi ro chưa ghi: bỏ qua test làm mất dịp lộ test chập chờn; một kho cho khoảng 90 worktree; làm phần bỏ qua trước khi chạy song song | hợp lý, suy luận | nhận, ghi vào §6 |

### Soát bộ chọn hiện tại so với yêu cầu mới (vòng 24) {#audit}

Đọc hết `domains/coding/rust/src/test/`, bộ ghi phụ thuộc Node (`scripts/lib/test-dep-recorder.mjs`), phần so đỏ của verify; đo trên fg-server từ 20/12.

**Đã có, dùng lại được:** bản đồ test Node dùng file nào, do máy ghi; đồ thị crate; cargo tự ghi file được nhúng lúc biên dịch (file `.d`, đã
kiểm với `core/observe`); bộ đọc JUnit; lý do chọn từng test Node; phép soát bỏ sót (`audit`); `release check` đã có mốc xanh theo
commit, bộ kiểm tra và môi trường (`CheckKey`, `recorded_green`), nhưng `coding verify` không dùng.

| # | Chệch | Bằng chứng | Hậu quả |
|---|---|---|---|
| A1 | **Chọn sót test Rust** | Chỉ coi `apps/`, `domains/`, `packages/` là nguồn Rust. Quét đường dẫn viết sẵn: 31 cặp nhúng file và 32 cặp đọc file nằm ngoài tầm nhìn, mỗi loại ở 10 crate. Đọc code, chưa thấy đỏ thật nào do nó | Verify xanh mà test liên quan chưa chạy. Dòng `p-cgys5qk6a2` |
| A2 | Không có kết quả | Bản đồ chỉ ghi tên file, không ghi nội dung và xanh hay đỏ | Không biết cái gì đã được chứng minh |
| A3 | So từ gốc nhánh | `collect_changed` luôn lấy merge base | Tầng trên chạy lại phần tầng dưới đã xanh |
| A4 | Rust chọn theo crate | §3 dòng 20; hai lần chạy hết oan | Chạy thừa |
| A5 | Node: 68% test đang có dính `fgos` | `fgos` phụ thuộc gần hết crate, nên sửa crate nào cũng chọn các test này | 74% test bị chọn (p50) |
| A6 | Thư mục được liệt kê tính cả cây con | `select_affected` so tiền tố; 33 test liệt kê `apps/fgos/` | Chạy thừa |
| A7 | Bản đồ cũ, không ai làm mới | Ghi một lần, 11/12; verify không ghi thêm; 21 trong 172 test chưa có, luôn chạy; phép soát mới chạy một lần | Chọn theo dữ liệu cũ, có thể thừa lẫn thiếu |
| A8 | Test nặng bị hoãn | 137 trong 145 lượt hoãn, 24 test (p50); verify vẫn báo đạt, bằng chứng không ghi test nào bị hoãn | Lỗi chỉ lộ ở lượt chạy toàn bộ |
| A9 | Chập chờn tính là xanh | 38 trong 196 lượt có file Node đỏ rồi xanh | Trái D7 nếu ghi thành mốc xanh |
| A10 | Chạy lại ở điểm rẽ nhánh gần như chạy hết | Không có thay đổi nên lập kế hoạch toàn bộ; chỉ lọc theo tên test, cargo vẫn `--workspace`; test đỏ của Node cũng làm cargo chạy | Góp phần vào 21 đến 54 phút mỗi lượt đỏ (chưa đo riêng) |
| A11 | nextest chưa sẵn sàng như tưởng | Khi bật, doctest luôn chạy cả workspace; nơi tìm báo cáo chỉ xét `CARGO_TARGET_DIR`, không xét `target-dir` trong `.cargo/config.toml` | Thử có thể đỏ oan hoặc chậm thêm |
| A12 | Cổng ngôn ngữ chưa thật sự chung | `Reached`, `PlanOutcome`, `run_body`, `--only` đều ghi cứng Rust và Node | Thêm ngôn ngữ phải sửa lõi, không chỉ viết bộ nối |
| A13 | Không ghi lý do chạy hết phía Rust | `rust_why` chỉ in ra, không vào file số đo | Phải dựng lại từ git mới biết |

Chạy lại đúng commit đã xanh chỉ tốn 3,6 trong 49,4 giờ cargo và 0,8 trong 14 giờ Node: nhớ theo commit gần như không lợi, phải nhớ theo đầu vào.

**Kết luận.** Chọn trước mà không có kết quả chỉ trả lời "cái gì có thể hỏng", không trả lời "cái gì chưa được chứng minh". Kết hợp hai bên
bằng một dấu đầu vào cho mỗi test, tính từ danh sách file nó dùng:

- dấu khác với điểm rẽ nhánh: test bị ảnh hưởng (`affected`);
- dấu đó chưa có kết quả xanh: chưa được chứng minh (`unproven`).

Một danh sách đầu vào phục vụ cả hai, nên phải **đủ trước đã**: thiếu file thì bộ chọn bỏ sót và kho kết quả báo xanh sai.
Kết quả đỏ, chập chờn, bị hoãn được ghi đúng tên, không bao giờ thành xanh.

### Bảng thời điểm và mức verify {#moments}

Owner đồng ý ở vòng 7. Mỗi thời điểm, cùng danh sách kiểm tra và độ rộng, là cấu hình.

| Thời điểm | Trả lời câu hỏi | Mức độ | Đỏ thì ai sửa |
|---|---|---|---|
| Xong unit (`after-unit`) | Phần này chạy đúng không? | Test của chính nó | Worker của unit |
| Phase vào plan (`after-phase`) | Có làm hỏng phần liên quan không? | Test bị ảnh hưởng bởi phase | Worker của phase, trên nhánh phase |
| Plan vào main (`before-land`) | Cả plan ghép lại đúng không? | Mọi loại kiểm tra; test bị ảnh hưởng, trừ phần đã xanh mà đầu vào không đổi | Lead của plan, trên nhánh plan |
| Nhánh gộp | Các plan ghép với nhau có hỏng không? | Tập trung chỗ các plan chạm nhau | Plan gây lỗi, trên nhánh của nó; plan khác đi tiếp |
| Phát hành (`before-release`) | Toàn bộ đúng không? | Toàn bộ | Theo quy tắc trunk đỏ hiện có |

## 4. Quyết định đã chốt

| ID | Quyết định (owner, chat 2026-12-29) |
|---|---|
| D1 | Làm land queue sau, không phải ngay: trước hết hết đỏ giả (p-ytwruswjbk, p-dsitfzygc6) và mỗi worktree một thư mục build (p-7uqio5zlge). |
| D2 | Verify là một hành động, chạy ở nhiều thời điểm với mức độ khác nhau; test là một phần của verify. Lõi verify là chung cho mọi mảng. (vòng 2 đến 14) |
| D3 | Mọi tầng dùng một chu trình: sync cha vào con, giải xung đột ở con, verify ở con, rồi merge lên cha. Lỗi sửa trên nhánh con. (vòng 6 đến 14) |
| D4 | Thời điểm, kiểm tra đi kèm và mức độ là cấu hình của project, theo bảng ở §3. Harness làm lõi và bộ nối ngôn ngữ. (vòng 7 đến 14) |
| D5 | Trọng tâm là nhớ kết quả xanh theo từng kiểm tra và nội dung đầu vào của nó; đầu vào không đổi thì không chạy lại, kể cả khi cha đổi. Lượt phát hành mặc định chạy toàn bộ. (vòng 7 đến 14) |
| D6 | Đo trước: chỉ ghi, chưa bỏ qua test nào; bật bỏ qua khi 7 ngày đo không có lần đoán sai. (vòng 10 đến 14) |
| D7 | Bốn điều không cấu hình được: đỏ, chập chờn hoặc 0 test không thành mốc xanh; chỉ hệ thống ghi mốc; nhánh không tự đổi luật verify của mình; không chắc đầu vào thì chạy. (vòng 13, 14) |
| D8 | Thứ tự năm việc ở §7; gom nhánh làm sau cùng và chỉ khi còn xếp hàng. (vòng 8 đến 14) |
| D9 | Bổ sung D8: làm nextest trước tiên (p-4kherrsc7g); nhớ kết quả biên dịch (sccache) chọn được theo thời điểm, đi cùng việc mỗi worktree một thư mục build. (owner đồng ý, vòng 15) |
| D10 | Chi tiết verify và test đến từ cấu hình của từng project, không viết cứng theo project này. (owner nêu vòng 13, nhắc lại vòng 15) |
| D11 | Đây là nâng cấp bộ chọn test đang có, không phải tool hay kho nhớ riêng. Độ rộng là `scope`: `own`, `affected`, `unproven`, `all`; mốc xanh là dữ liệu bộ chọn đọc và luôn được ghi. (vòng 16 đến 20) |
| D12 | Giữ cấu trúc `verify.checks` và `verify.moments`, giữ tên thời điểm `land`. `scope` là tham số lệnh của kiểm tra. (vòng 17 đến 20) |
| D13 | Ba lớp cấu hình: project đặt cách verify, máy giữ trần tài nguyên, harness giữ D7 và mặc định; project chỉ xin trong trần. (vòng 15 đến 20) |
| D14 | Thay phần "giữ tên thời điểm `land`" của D12: tên các thời điểm chưa chốt, xem §3 dòng 41. Phần còn lại của D12 giữ nguyên. (owner, vòng 21) |
| D15 | Tên các thời điểm: `after-unit`, `after-phase`, `before-land` (thay `land`), `before-release`. Dùng tên dễ hiểu, không dùng tên ví von. (owner, vòng 21 đến 23) |
| D16 | Bộ chọn trả lời hai câu cùng lúc cho mỗi test: "có thể bị ảnh hưởng không" và "đã được chứng minh chưa", từ một dấu đầu vào chung. (owner, vòng 19, 24, 25) |
| D17 | Thay thứ tự ở D8 và D9: đủ danh sách đầu vào; ghi kết quả từng test và đo 7 ngày; bật bỏ qua; một verify cho mọi thời điểm. nextest thử song song sau khi sửa hai lỗi ở [A11](#audit). Gom nhánh vẫn sau cùng. (owner, vòng 25) |
| D18 | sccache bật, tắt theo từng kiểm tra là bắt buộc trong đợt này, không còn được phép nợ. Bật cho verify trên thư mục build mới, tắt cho worker đang sửa code. (owner, vòng 27) |
| D19 | Vẫn làm phần bỏ qua test đã chứng minh trong đợt này, giữ thứ tự D17, có vá các lỗ hổng cố vấn nêu. Shaper đã khuyên hoãn. (owner chọn B ở Q3, vòng 35) |
| D20 | Thiết kế dùng cho mọi project, không chỉ project Rust. (owner, vòng 33) Cách bật `unproven` ở §6 thay mốc "7 ngày không đoán sai" của D6; phần này là đề xuất, chờ duyệt cùng §6. |
| D21 | Thay D19 và phần thứ tự của D17: hoãn phần bỏ qua test đã chứng minh. Làm trước: bộ chọn, kết quả từng test, bộ nối chung, một verify, chạy song song; đo lại rồi owner mới quyết có xây phần bỏ qua không. (owner đổi sang A sau khi shaper giải thích, vòng 36) |

## 5. Q&A log

- 2026-12-29: owner hỏi có nên làm merge queue; đồng ý mở dòng backlog và discussion.
- 2026-12-29, vòng 1 (shaper): khảo sát, ghi §3. Hỏi Q1.
- 2026-12-29, vòng 2: owner hỏi verify khác gì land, và nêu rằng cửa này nhập nhằng giữa hành động và thời điểm: khác thời điểm vẫn có thể là cùng một hành động, chỉ khác mức độ. Ghi thành §3 dòng 12.
- 2026-12-29, vòng 3: owner xác nhận cách hiểu ở §3 dòng 12 nhưng bảo khoan chốt; hỏi verify và test có cùng bản chất không, và release check là verb chung hay riêng coding. Ghi §3 dòng 13, 14. Sửa §3 dòng 1: release nhường verify, không phải ngược lại.
- 2026-12-29, vòng 4: owner đồng ý test là một phần của verify. Còn mở: verify có là hành động chung cho cả mảng không có code không.
- 2026-12-29, vòng 5: owner đồng ý verify là hành động chung cho mọi mảng; nhờ giải thích Q1.
- 2026-12-29, vòng 6: owner: nhìn rộng ra cả plan nhiều phase; chu trình sync cha vào con, giải xung đột, verify, merge lên cha; hỏi gộp kiểu gì, worker nhận lỗi của mình thế nào, thế giới làm sao; mỗi thời điểm cần mức verify khác nhau, engine cấu hình càng chi tiết càng tiết kiệm. Rút Q1, ghi §3 dòng 16 đến 21.
- 2026-12-29, vòng 7: owner đồng ý đánh đổi ở dòng 18; yêu cầu ghi bảng mức verify theo thời điểm, cấu hình được kèm phương pháp kiểm tra; quan trọng nhất là cô lập phần mới đổi và khoanh vùng ảnh hưởng của riêng nó. Nêu thêm: đã xây bộ chọn test mà vẫn vô dụng. Shaper đo và ghi dòng 20, 22.
- 2026-12-29, vòng 8: owner đồng ý lấy "nhớ kết quả đã xanh" làm trọng tâm, gom lô thành việc phụ; hỏi có phải chỉ đối chiếu với mốc đã xanh. Ghi dòng 23.
- 2026-12-29, vòng 8 (tiếp): owner hỏi mốc ghi nhận những gì. Ghi dòng 24.
- 2026-12-29, vòng 9: owner hỏi bảng ghi có bị to không. Đo, ghi dòng 25.
- 2026-12-29, vòng 10: owner bảo làm, và nghiên cứu cách tổ chức bảng ghi để ghi nhanh, đọc nhanh. Đo, ghi dòng 26 đến 29.
- 2026-12-29, vòng 11: owner đồng ý đo trước, chưa bỏ qua test nào; hỏi nhiều agent cùng ghi một file thì sao. Đo, ghi dòng 30.
- 2026-12-29, vòng 12: owner hỏi có phải làm một tool harness cho mọi test, và có xung đột với nextest, Go, Python, Node không. Ghi dòng 31.
- 2026-12-29, vòng 13: owner: bộ nối do harness làm, mọi chi tiết phải cấu hình được bởi project. Viết bản nháp §6, §7.
- 2026-12-29, vòng 14: owner đồng ý bốn điều không cấu hình và thứ tự năm việc; ghi D2 đến D8. Bàn biên dịch: đo, ghi dòng 33 đến 35.
- 2026-12-29, vòng 15: owner đồng ý thêm nextest và sccache theo thời điểm; yêu cầu các project tự cấu hình thay vì viết cứng. Ghi D9, D10, dòng 36 đến 38, tiêu chí nghiệm thu nháp.
- 2026-12-29, vòng 16: owner hỏi có nên dùng scope thay breadth. Đổi, ghi dòng 39.
- 2026-12-29, vòng 17: owner nhắc cấu trúc cấu hình đã có checks và moments. Bỏ dạng mới trong nháp, giữ cấu trúc cũ; sửa §6, dòng 39.
- 2026-12-29, vòng 18: owner thấy tên memory chưa ổn. Đề xuất `resultCache`, ghi dòng 40.
- 2026-12-29, vòng 19: owner: chức năng của nó đúng nhất là bộ chọn. Bỏ khái niệm riêng, thành giá trị `unproven` của `scope`; sửa §6, dòng 40.
- 2026-12-29, vòng 20: owner đồng ý tên mới, giữ `land`, máy giữ trần; nói thảo luận đã rõ. Ghi D11 đến D13, đổi nguồn, thêm điều kiện an toàn và tiêu chí 11. Hỏi Q2.
- 2026-12-29, vòng 21: owner: tên các thời điểm chưa chốt, hỏi `land` là gì. Rút câu duyệt `q-25chrktb3k`, ghi D14, dòng 41.
- 2026-12-29, vòng 22: owner muốn tên thú vị hơn. Đưa ba bộ, ghi dòng 42.
- 2026-12-29, vòng 23: owner thấy các bộ tên ví von khó hiểu. Dùng bộ tên dễ hiểu, ghi D15; hỏi lại Q2.
- 2026-12-29, vòng 24: owner chọn "Chưa duyệt, sửa thêm" (`q-flllmhgjq3`): soát kỹ bộ chọn hiện tại so với yêu cầu mới; chọn trước mà thiếu resultCache là chưa đủ. Ghi mục Soát bộ chọn. Đề xuất đổi thứ tự việc, chờ owner.
- 2026-12-29, vòng 25: owner đồng ý thứ tự mới, và nhấn bộ chọn phải trả lời cùng lúc hai câu "có thể bị ảnh hưởng" và "chưa được chứng minh". Ghi D16, D17, viết lại §6, §7. Hỏi lại Q2.
- 2026-12-29, vòng 26: owner hỏi lưu bằng gì, có phải SQLite luôn không. Có: một file SQLite cho cả danh sách đầu vào và kết quả, thay `test-deps.json`; ghi vào §6. Bản này chưa lên main: land bị từ chối `land-base-overlap` vì checkpoint đã thêm hai dòng vào cùng file.
- 2026-12-29, vòng 27: owner hỏi biên dịch có nằm trong đợt này không; đồng ý đổi sccache thành bắt buộc. Ghi D18, sửa tiêu chí 14, thêm một việc ở §7.
- 2026-12-29, vòng 28: owner duyệt (`q-xp6qpmus6a`) rồi bảo khoan chốt: rà việc fg-server2 đang làm trước, và rà rất khắt khe. Nêu thước đo bin, config, doctrine; kết quả test theo chuẩn JUnit. Đưa discussion về `open`. Ghi mục Đối chiếu.
- 2026-12-29, vòng 29: trao đổi trực tiếp với phiên fg-server2 qua mailbox. Họ nhận năm lỗi, nêu bài học phase 7 và điều phải giữ khi chuyển sang JUnit. Ghi P8 đến P11; §6 viết lại sau khi họ land.
- 2026-12-29, vòng 30: owner báo p-dsitfzygc6 và p-hhhbys4pzz đã đóng, p-ytwruswjbk còn mở (ba cách vá đều bị review chặn; thuộc plan 1405): thêm lý do cho P2. Owner chọn tắt tạm `mailbox.remote.bodyRef` để hai phiên trao đổi được.
- 2026-12-29, vòng 32: soát lần hai bản sửa của fg-server2; owner cho phép nhờ cố vấn Fable đánh giá khi cần thiết. Đã nhờ một lượt.
- 2026-12-29, vòng 33: owner nhắc thiết kế không chỉ cho project Rust. Ghi P12. Lượt cố vấn trước mất kết quả khi đổi phiên; đã nhờ lại, kèm ràng buộc này.
- 2026-12-29, vòng 34: cố vấn trả lời; kiểm trong code, ghi bảng xử lý. Hỏi owner Q3 trong chat.
- 2026-12-29, vòng 35: owner chọn B. Ghi D19, D20; viết lại §6 và §7.
- 2026-12-29, vòng 36: owner chưa rõ "bỏ qua" nghĩa là gì; sau khi giải thích, owner chọn A. Ghi D21, sửa §6 và §7: phần bỏ qua ra khỏi đợt này.
- 2026-12-29, vòng 37: fg-server2 land `ffca8e6507`. Đối chiếu, ghi P13 đến P18, chỉnh §6 và §7; không đổi quyết định nào. Hỏi Q4.

### Q1

Gom lô bằng quy trình trên công cụ đã có, hay xây hàng đợi trong code? Câu hỏi: `q-mdj7rl5apq`, đã rút ở vòng 6. Khuyến nghị lúc hỏi: quy trình.

### Q2

Duyệt thiết kế và tiêu chí nghiệm thu để chuyển sang lập kế hoạch.

### Q3

Hoãn việc bỏ qua test đã chứng minh, làm chạy song song trước rồi đo lại? Sẽ thay phần thứ tự của D17 và cách bật ở D6. Hỏi trong chat, vòng 34. Khuyến nghị: hoãn (A). Owner chọn B ở vòng 35, rồi **đổi sang A ở vòng 36** khi đã rõ nghĩa của "bỏ qua".

### Q4

Duyệt bản thiết kế đã chỉnh theo bản fg-server2 land (D2 đến D21, 17 tiêu chí) để chốt và chuyển sang lập kế hoạch. Câu hỏi: `q-sdzslyg7jc`. Khuyến nghị: Approve.

## 6. Thiết kế {#design}

Bản viết lại ở vòng 35, sửa ở vòng 36, theo D2 đến D21, [P1 đến P18](#peer) và [F1 đến F12](#advisor). Đã đối chiếu với bản fg-server2 land (vòng 37, P13 đến P18). **Chờ owner duyệt lại (Q4).**

**Ý chính.** Verify là một hành động, chạy ở nhiều thời điểm với mức độ khác nhau. Bộ chọn test trả lời hai câu cho từng test: có thể bị ảnh hưởng không, đã được
chứng minh chưa. **Đợt này chỉ câu thứ nhất quyết định test nào chạy; câu thứ hai được ghi và báo, chưa bớt test nào (D21).** Test chạy song song. Lỗi sửa trên nhánh con
gây ra nó. Dùng được cho mọi project, không riêng project Rust.

**Ranh giới (P1, P12).**

| Lớp | Giữ gì |
|---|---|
| Lõi (bin) | Thời điểm, dấu đầu vào, kho kết quả, so với điểm rẽ nhánh, bằng chứng, bốn điều ở D7. Không biết tên ngôn ngữ hay công cụ nào |
| Bộ nối ngôn ngữ (bin, khai được bằng config) | Hợp đồng ở bảng dưới |
| Config của project | Kiểm tra, thời điểm, độ rộng, bộ chạy test, số test cùng lúc, đầu vào khai thêm |
| Doctrine | Khi nào gọi verify, ai sửa khi đỏ, khi nào nhờ người |

| Bộ nối giao | Bắt buộc | Thiếu thì |
|---|---|---|
| Danh sách test, lấy trước khi chạy | có | không chạy, báo rõ |
| Chạy một nhóm test hoặc tất cả, ra file JUnit và mã thoát | có | không chạy, báo rõ |
| Đầu vào của từng test trong lượt vừa chạy, gồm công cụ và môi trường | không | test luôn chạy |
| Thay đổi này chạm test nào, kèm lý do | không | chạy tất cả |

Có bộ nối Rust, bộ nối Node, và **bộ nối chung** khai bằng config (lệnh liệt kê, lệnh chạy, nơi để file JUnit) cho ngôn ngữ còn lại. Cargo, `.d`, `Cargo.lock`,
nextest, sccache chỉ nằm trong bộ nối Rust. Công cụ của ngôn ngữ đã tự nhớ kết quả xanh (như Go) thì dùng của nó, lõi không làm lại.

**Dấu đầu vào.** Đơn vị nhỏ nhất là thứ bộ nối liệt kê được (file test, hoặc kiểm tra). Dấu là hash của: nội dung mọi đầu vào, danh sách tên trong thư mục nó
duyệt, lệnh, cách chọn nhóm khi biên dịch, phiên bản công cụ và bộ chạy thật sự dùng, bản fgOS, hệ điều hành, biến môi trường có ảnh hưởng, và `{base}` nếu kiểm tra dùng
nó. File đã commit lấy hash từ git; file đang sửa hoặc chưa theo dõi thì băm nội dung thật (F2). Đường dẫn đã tìm mà không có cũng là đầu vào (F3).

**Mỗi kết quả giữ danh sách đầu vào của chính lượt đó (F1).** Muốn bỏ qua một test thì phải có một lượt xanh mà mọi đầu vào của lượt đó còn y nguyên bây giờ. Danh sách
của nhánh khác không bao giờ thay danh sách này.

Khi phần bỏ qua được bật (chưa làm trong đợt này), hai câu kết hợp như sau; đợt này ô "bỏ qua" ở hàng đầu vẫn chạy:

| | Đã xanh với dấu này | Chưa xanh với dấu này |
|---|---|---|
| **Dấu khác điểm rẽ nhánh** (có thể bị ảnh hưởng) | bỏ qua | **chạy** |
| **Dấu giống điểm rẽ nhánh** (không bị ảnh hưởng) | bỏ qua | không phải việc của nhánh; báo tên, để lượt chạy toàn bộ xử lý |

Test main vừa thêm, và đường dẫn không xếp được, thì chạy.

```mermaid
flowchart LR
  S[Sync cha vào con] --> D[Tính dấu từng test]
  D --> A{Khác điểm rẽ nhánh?}
  A -- không --> K[Không chạy]
  A -- có --> R[Bộ nối chạy test song song, ra JUnit]
  R --> W[Ghi kết quả từng test, và test nào đáng lẽ bỏ qua được]
  W -- đỏ --> F[Con tự sửa trên nhánh của mình]
  F --> S
  W -- xanh --> U[Merge lên cha]
  K --> U
```

**Kết quả test (P2, P10, F8).** Đọc từ JUnit, không đoán từ chữ in ra.

- Tên đầy đủ: bộ nối, suite, classname, tên. Hai test trùng tên đầy đủ là lỗi.
- So với danh sách lấy trước khi chạy: test không có kết quả là **thiếu**, không phải xanh. Thiếu file, file cụt, hoặc mã thoát khác 0 mà file toàn xanh: **đỏ chưa đủ tên**, không bao giờ là đỏ sẵn của main.
- Năm loại: xanh, đỏ, chập chờn, bị hoãn hoặc bỏ qua, thiếu. Chỉ xanh ngay lần đầu mới là mốc. Dấu nào từng đỏ hoặc chập chờn thì không được bỏ qua (F4).
- Lỗi biên dịch, chết vì tín hiệu, guard: đỏ, đi đường báo riêng; lượt chạy lại không được xoá (N1).
- So với điểm rẽ nhánh chỉ khi cùng tên đầy đủ, cùng bộ chạy và cùng cách chọn nhóm.

**Kho dữ liệu của bộ chọn.** Một file SQLite mỗi máy dưới `.fgos/runtime`, chỉ ghi thêm dòng, không ghi đè; danh sách đầu vào giống nhau thì lưu một lần. Nó thay
`test-deps.json`, bỏ file cũ trong cùng đợt. Chỉ harness ghi, gộp một lần cuối mỗi lượt. Ghi không được thì bỏ, không làm test đỏ; mất hoặc hỏng file thì chạy lại.
Bằng chứng verify ghi rõ test nào đã chạy, bỏ qua vì đã xanh, bị hoãn, chập chờn, thiếu.

**Độ rộng (`--scope`).** `own`: test đã đổi, và test cùng gói với file đã đổi; bộ nối không biết gói thì bằng `affected`. `affected`: câu thứ nhất. `all`: toàn bộ. `unproven` (cả hai câu)
chưa có trong đợt này.

**Quyết phần bỏ qua sau (D21).** Khi các việc khác đã xong và test đã chạy song song, báo cáo cho owner: phần bỏ qua bớt được bao nhiêu phần trăm **thời gian**, và một lượt test
(p50) còn dài bao nhiêu. Mốc gợi ý để đáng xây: từ 30% và trên 10 phút. Owner quyết.

Nếu xây, thì bật theo cách sau (thay cách đo ở D6; đề xuất, duyệt lại lúc đó). Bật riêng cho từng bộ nối, khi đủ cả ba:

1. Danh sách đầu vào đã đủ (p-cgys5qk6a2), và mỗi worktree một thư mục build (đã có trên main, P13); kết quả ghi trước đó bỏ.
2. Đo ít nhất 7 ngày **và** ít nhất 1.000 lần chạy lại test có dấu đã xanh, không lần nào đỏ. 0 trên 1.000 nghĩa là tỉ lệ sai nhiều khả năng dưới 0,3%. Con số là config.
3. Lượt chạy toàn bộ hằng ngày không thấy test đỏ nào mà bộ chọn đã nói "không bị ảnh hưởng".

Sau khi bật: luôn chạy lại 5% số test đáng lẽ bỏ qua (config), để vẫn thấy test chập chờn và đoán sai. Lượt hằng ngày so với kho. Một lần trái ngược thì tự về `affected`, ghi lý do,
và không tự bật lại. Đỏ rồi xanh khi chạy lại vẫn tính là trái ngược, trừ khi test đó đã có tên trong danh sách chập chờn từ trước.

**Cấu hình.** Giữ cấu trúc `verify.checks` và `verify.moments`. Ví dụ minh hoạ, tên khoá do planner đặt:

```yaml
verify:
  checks:
    - { name: tests-own,      run: [fgos, coding, test, run, --scope, own,      --base, "{base}"] }
    - { name: tests-affected, run: [fgos, coding, test, run, --scope, affected, --base, "{base}"] }
    - { name: tests-all,      run: [fgos, coding, test, run, --scope, all] }
  moments:
    after-unit:     [[tests-own]]
    after-phase:    [[tests-affected]]
    before-land:    [[plan-contract, authority, fmt, citations], [tests-affected]]
    before-release: [[authority, fmt], [tests-all]]
  tests:
    go:                                     # ví dụ bộ nối chung
      list: [./scripts/list-tests.sh]
      run: [gotestsum, --junitfile, "{report}", --, "{tests}"]
```

| Ai đặt | Đặt gì |
|---|---|
| Project (đọc từ main checkout) | Thời điểm, kiểm tra, độ rộng; bộ chạy test và nơi để báo cáo; test luôn chạy; đầu vào khai thêm; số test cùng lúc; hoãn test nặng; số lần chạy lại; dùng sccache hay không |
| Máy | Trần số test và lượt biên dịch cùng lúc; có cho dùng sccache, tối đa bao nhiêu GB; giữ kết quả bao nhiêu ngày |
| Harness, không cấu hình được | D7; mặc định theo ngôn ngữ |

**Rủi ro còn lại (F12).** Bỏ qua test làm mất dịp lộ test chập chờn (đỡ bằng phần 5%). Một kho cho khoảng 90 worktree, và đường ghi từ sandbox chưa thiết kế.
Hai rủi ro đầu chủ yếu thuộc phần bỏ qua, nay đã hoãn. Chạy song song có thể làm đỏ test dùng chung trạng thái hoặc có hạn giờ cứng; đã có một ca thật khi máy tải cao (P18).

**Tiêu chí nghiệm thu**

1. [core] Với mỗi ca trong bộ mẫu (file nhúng từ ngoài gói, file đọc lúc chạy, thư mục được duyệt, file đang sửa chưa commit), sửa nó thì test dùng nó được chọn. File đã theo dõi mà không có trong danh sách nào thì không chọn gì, và lý do được in ra.
2. [core] Bộ nối Rust: `Cargo.lock` chỉ đổi liên kết, hoặc file ngoài gói đổi, không làm chạy cả workspace; thêm hay nâng gói ngoài vẫn chạy hết.
3. [core] Với mỗi test của mọi bộ nối, bộ chọn trả lời cả hai câu kèm lý do, và ghi lý do vào số đo.
4. [core] Kết quả đọc từ JUnit, theo năm loại; ca thiếu file, file cụt, thiếu test, trùng tên, mã thoát trái với file đều không thành xanh.
5. [core] Bằng chứng verify nêu số và tên test bị bỏ qua, bị hoãn, chập chờn, thiếu.
6. [core] Bốn điều ở D7 có test chứng minh. Khi tiến trình ghi bị giết, 20 lượt cùng ghi, hoặc file kho hỏng, kết quả verify giống hệt khi kho trống.
7. [core] Ca hai nhánh ở F1 có test: danh sách do nhánh B ghi không thay danh sách của lượt xanh ở nhánh A.
8. [core] Mỗi lượt ghi test nào đáng lẽ bỏ qua được và thời gian của nó, nhưng vẫn chạy đủ test bị ảnh hưởng.
9. [core][live-proof: supervisor] Sau khi chạy song song đã bật, có báo cáo cho owner: phần trăm thời gian bớt được, p50 thời gian test, số lần chạy lại và số lần trái ngược.
10. [core] Unit, phase, nhánh, phát hành đi qua một hành động verify với tên thời điểm ở D15; đường cũ thừa đã bỏ.
11. [core] Chạy lại ở điểm rẽ nhánh chỉ chạy ngôn ngữ có test đỏ và dùng lại kết quả đã có; test chập chờn không làm đổ lỗi oan. Giữ điều đã có (P14): chỉ các crate nhánh đã chọn, và guard đỏ không bị lượt chạy lại xoá.
12. [core] Ba project mẫu chạy cùng một bản fgOS: hai project cấu hình khác nhau, và một project không có Rust lẫn Node, chỉ dùng bộ nối chung, có kết quả từng test. Project không vượt trần của máy, kể cả khi hai lượt verify chạy cùng lúc (P17); con số ở §3 dòng 36 đọc từ config.
13. [core] Lõi không nhắc tên ngôn ngữ hay công cụ của ngôn ngữ; có kiểm tra tự động giữ điều này.
14. [core] Danh sách đầu vào do harness ghi mỗi lượt test chạy, không cần ai chạy `refresh`.
15. [core] Số test cùng lúc là config của mọi bộ nối. Bộ nối Rust: có số đo nextest trước và sau trên cùng bộ test, bật khi thời gian chạy test giảm ít nhất 30% và không có test đỏ mới; test có hạn giờ cứng được tìm và xử lý trước.
16. [core] Bộ nối Rust: sccache bật, tắt theo từng kiểm tra; worker đang sửa code không bị bật theo; máy không có sccache thì vẫn chạy và báo lý do; có số đo trên thư mục build mới.
17. [debt-ok] Theo dõi được file đọc lúc chạy của nhóm test Rust khó theo dõi; chưa được thì chúng luôn chạy khi có thay đổi.

**Không làm:** bỏ qua test đã chứng minh (D21, quyết sau bằng số đo); làm bản thân việc biên dịch nhanh hơn (chia crate, liên kết), đo lại sau khi bộ chọn mới chạy; bộ nối riêng cho Go, Python khi chưa có project cần (đã có bộ nối chung); dùng chung kết quả giữa các máy; tự động revert; gom nhánh (p-cafuievjnm).

**Còn mở, giao planner:** cách theo dõi file đọc lúc chạy của Rust và chi phí; đường ghi kết quả từ trong sandbox; thu hẹp nhóm test Node dính
`fgos` (A5) và test liệt kê thư mục (A6); ai còn dùng `fgos release check`; project khác có khai thời điểm `land` hoặc đọc `FGOS_VERIFY_SCOPE` không.

## 7. Danh mục hạng mục / task {#tasks}

Đợt của fg-server2 đã lên main (`ffca8e6507`), nên bắt đầu được ngay khi owner duyệt. Thứ tự theo D21.

### 1. Hợp đồng bộ nối và đủ danh sách đầu vào {#task-inputs}
Tách phần Rust, Node khỏi lõi theo hợp đồng ở §6. Bộ nối Rust dùng file `.d` của cargo, bộ nối Node dùng bộ ghi sẵn có; sửa chọn sót và chạy hết oan; tự làm mới. Tiêu chí 1, 2, 3, 13, 14, 17.
Nguồn: p-cgys5qk6a2, p-wml7z4k6zz, p-tvljgdrmqy.

### 2. Kết quả từng test, bộ nối chung, bắt đầu đo {#task-results}
Đọc JUnit, năm loại kết quả, kho kết quả giữ danh sách của từng lượt, bằng chứng verify, bộ nối chung. Ghi test nào đáng lẽ bỏ qua được, nhưng vẫn chạy đủ. Tiêu chí 4, 5, 6, 7, 8, 9. Sau việc 1.

### 3. Chạy test song song {#task-nextest}
Số test cùng lúc khai trong config, trong trần của máy. Bộ nối Rust: nextest (p-4kherrsc7g), sửa hai lỗi ở A11 và xử lý test có hạn giờ cứng (P18) trước rồi đo. Tiêu chí 15.

### 4. Một verify cho mọi thời điểm {#task-one-verify}
Đổi tên thời điểm, đưa con số viết cứng ra config, làm nốt phần chạy lại khi đỏ (P14). Sửa D-ADR0104. Tiêu chí 10, 11, 12.

### Song song: sccache theo từng kiểm tra {#task-compile-cache}
Trong bộ nối Rust. Hôm nay `verify.compileCache` là một công tắc cho cả máy. Cho mỗi kiểm tra tự chọn, trong trần của máy. Nên làm sớm: mỗi
worktree nay có thư mục build riêng, lần đầu phải biên dịch từ đầu (P13). Cần cài sccache trên máy. Tiêu chí 16.

### Sau đợt này: bỏ qua test đã chứng minh {#task-unproven}
Không nằm trong plan của đợt này. Báo cáo ở tiêu chí 9 đưa owner quyết. Dòng backlog riêng: p-geotwljkx4.
