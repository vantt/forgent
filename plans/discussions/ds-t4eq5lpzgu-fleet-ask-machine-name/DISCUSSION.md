---
id: ds-t4eq5lpzgu
title: "fgos fleet ask: which machine names it accepts, and what it says for a name it does not know"
status: open
domain: coding
source:
  - p-oor3otdl4c
created: 2026-12-31
---

discussion: open

# fgos fleet ask: tên máy nào được nhận, và trả lời gì khi không biết tên

## 1. Trạng thái hiện tại

Domain: coding. Nguyên nhân lỗi đã chứng minh trên máy thật. Hướng sửa ở §3 là đề xuất, chưa chốt.
Đề tài sổ định danh chung (máy, phiên agent, địa chỉ) đã tách sang p-ofj47ikhk4 theo ý owner (vòng 9); ở đây chỉ còn tên máy của `fleet ask`.

## 2. Mục tiêu & đề bài

`fgos fleet ask <máy> <câu hỏi>` chỉ nhận id đầy đủ của máy. Tên ngắn mà các lệnh khác in ra, hoặc một tên gõ sai, đều nhận `unreachable`, đọc như lỗi mạng. Cần: nhận tên ngắn; tên không khớp máy nào thì từ chối bằng một từ nói đúng điều đó, kèm các tên đã biết.

Nguyên nhân: `run` trong `apps/fgos/src/wiring/fleet/ask.rs` so sánh nguyên văn tên gõ vào với id trong `usable_peers`; không khớp thì trả `unreachable`. Đo ngày 2026-12-31 từ fg-server:

| Tên gõ | Trả lời |
|---|---|
| `fg-server2-jdp2bv` | `done`, 0,5 giây |
| `fg-server2` | `unreachable` |
| `nosuch-box` | `unreachable` |
| `fg-server` (chính máy này) | `unreachable` |
| `design-lap-iezwlz` (khoá đã xác nhận, nhưng không có trong các máy nối được) | `unreachable` |

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái |
|---|---|---|
| 1 | Nhận id đầy đủ hoặc tên ngắn; id đầy đủ khớp trước; tên ngắn trùng nhiều máy thì từ chối và liệt kê id (identity spec, quy tắc 4) | đề xuất |
| 2 | Tên không biết: từ riêng `unknown-machine` kèm danh sách tên; `unreachable` chỉ còn cho máy đã biết mà chưa nối được | đề xuất |
| 3 | Hỏi chính máy mình: nói rõ là máy này, không nói `unreachable` | đề xuất |
| 4 | Tên do máy kia tự đặt (alias): sổ live của Identity đã giữ `handle` của máy | đề xuất, chưa kiểm với một máy có alias |
| 5 | Phép tra tên máy nằm ở Identity, để `fleet start` và `fleet stop` sau này dùng chung | đề xuất |
| 6 | Định danh agent: một dòng cho mỗi agent, tra được bằng mọi định danh, không trùng, quản lý rotate | đã tách sang p-ofj47ikhk4 (vòng 9) |

## 4. Quyết định đã chốt

Chưa có.

## 5. Q&A log

- 2026-12-31 (vòng 1) — Shaper: tái hiện lỗi, tìm ra nguyên nhân (§2), ghi hướng sửa (§3).
- 2026-12-31 (vòng 2) — Owner: "Chổ này có phải là dùng để bàn về định danh hay không? Địn danh máy hay định danh agent? bảng định danh này nên quản lý tất cả các khả năng định danh của 1 agent ở các mức độ, đảm bảo không trùng định danh, tìm được bằng bất ký định danh nào để suy ra 1 dòng duy nhất. Quản lý được rotate (agent mới rotate thay thế agent cũ). Hiện có bao nhiêu fields liên quan đến định danh?" Shaper: ở đây chỉ là tên máy. Bản ghi agent (`packages/identity/rust/src/directory.rs`) có 32 trường, 12 trường tra được, thêm nhãn tab đọc trực tiếp. Chỉ handle và vai được chặn trùng khi ghi; rotate tạo bản ghi mới và chuyển vai, bản ghi không có trường trỏ về đời trước.
- 2026-12-31 (vòng 3) — Owner: "nếu gom thì giải luôn vấn đề gốc?" Shaper: chỉ khi p-ofj47ikhk4 thêm ba điều kiện: định danh do hệ thống cấp chỉ một phiên sống được giữ; rotate ghi ai thay ai; mọi nơi tra từ sổ này. Lỗi mở hai phiên (p-ncbcwj56cz) vẫn phải sửa riêng ở chỗ khởi động phiên; lỗi trùng pane (p-dt57cqoozc) chưa rõ nguyên nhân.
- 2026-12-31 (vòng 4) — Owner: "vậy sổ máy riêng và sổ phiên riêng hay chung?" Shaper đề xuất: một sổ, hai bảng (máy, phiên), một cửa tra; phiên trỏ về một máy.
- 2026-12-31 (vòng 5) — Owner: "cái địa chỉ có thể có nhiều địa chỉ trỏ tới 1 máy đúng không và làm sao để chống trùng địa chỉ và dùng địa chỉ loại nào cũng có thể tìm ra máy." Shaper: đúng, hiện 1 đến 16 IP cho mỗi máy. Đề xuất: địa chỉ là đường tới, không phải danh tính; bảng con địa chỉ trỏ về id máy; tranh chấp thì ai chứng minh được khoá ở địa chỉ đó mới giữ; IP nội bộ trùng thì liệt kê.
- 2026-12-31 (vòng 6) — Owner: "lúc nãy em nói phần địa chỉ phiên thì không thuộc phần thỏa luận này, hay cover chung được?" Shaper: cover chung được trong p-ofj47ikhk4, cùng một cơ chế; thảo luận này giữ phần tên máy của `fleet ask`. Chưa ghi gì vào p-ofj47ikhk4, chờ owner đồng ý.
- 2026-12-31 (vòng 7) — Owner: "như vậy là tách thảo luận đúng không". Shaper: đúng; ở đây chỉ còn `fleet ask`, sổ định danh bàn ở thảo luận mới của p-ofj47ikhk4.
- 2026-12-31 (vòng 8) — Owner: "vậy có nên làm p-ofj47ikhk4 trước?" Shaper: bàn song song, không chờ nhau; trong đó đề xuất làm chống trùng và rotate trên từng máy trước, rồi bảng máy và địa chỉ, rồi đồng bộ giữa các máy.
- 2026-12-31 (vòng 9) — Owner: "ok đồng ý, tách đi". Shaper soạn đề bài mới của p-ofj47ikhk4 (`row-p-ofj47ikhk4.md` cạnh file này). `fgos session write` từ chối ghi từ worktree này (`write-root-not-main-checkout`), nên nhờ thư ký ghi và mở phiên bàn.

## 6. Thiết kế đã chốt {#design}

Chưa có.

## 7. Danh mục hạng mục / task {#tasks}

Chưa có.
