---
id: ds-t4eq5lpzgu
title: "fgos fleet ask: which machine names it accepts, and what it says for a name it does not know"
status: open
domain: coding
source:
  - p-oor3otdl4c
created: 2026-12-31
planner: head:shaper-p-oor3otdl4c
host: fg-server-sqs7es
---

discussion: open

## Hand-off

- **Outcome:** `fgos fleet ask` nhận id đầy đủ hoặc tên ngắn của máy, và nói đúng lý do khi không hỏi được.
- **Constraints:** tra tên ở Identity, một cửa; không đoán khi trùng; không đổi giao thức `message-bus`; bản ghi và gói gửi đi vẫn dùng id đầy đủ.
- **Non-goals:** tra bằng địa chỉ mạng, bảng máy mới, định danh phiên agent (p-ofj47ikhk4); `fleet start` và `fleet stop` (plan 261229-1210, dùng lại cửa này khi làm).
- **Acceptance criteria:**
  1. [core] Tên ngắn của một máy đã nối cho cùng câu trả lời như id đầy đủ, và trường `machine` là id đầy đủ.
  2. [core] Tên không khớp máy nào đã biết được trả lời `unknown-machine`, kèm danh sách tên các máy đã biết; không gửi gì đi.
  3. [core] Tên ngắn khớp nhiều máy được trả lời `ambiguous-machine` kèm id của chúng; id đầy đủ luôn khớp trước.
  4. [core] Tên của chính máy này được trả lời `this-machine`.
  5. [core] Máy đã biết nhưng chưa nối được vẫn trả lời `unreachable` ngay.
  6. [core] Phép tra nằm trong crate Identity; mô tả lệnh và spec fleet-coordination nói đúng các từ trên.
- **Open points:** không có.
- **Domains:** coding. **Source:** p-oor3otdl4c.

# fgos fleet ask: tên máy nào được nhận, và trả lời gì khi không biết tên

## 1. Trạng thái hiện tại

Domain: coding. Nguyên nhân lỗi đã chứng minh trên máy thật. Hướng sửa đã chốt ở §4, chờ owner duyệt.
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
| 1 | Nhận id đầy đủ hoặc tên ngắn; id đầy đủ khớp trước; tên ngắn trùng nhiều máy thì từ chối và liệt kê id (identity spec, quy tắc 4) | đã chốt, §4 |
| 2 | Tên không biết: từ riêng `unknown-machine` kèm danh sách tên; `unreachable` chỉ còn cho máy đã biết mà chưa nối được | đã chốt, §4 |
| 3 | Hỏi chính máy mình: nói rõ là máy này, không nói `unreachable` | đã chốt, §4 |
| 4 | Tên do máy kia tự đặt (alias): sổ live của Identity đã giữ `handle` của máy | D3; chưa kiểm với một máy có alias |
| 5 | Phép tra tên máy nằm ở Identity, để `fleet start` và `fleet stop` sau này dùng chung | đã chốt, §4 |
| 6 | Định danh agent: một dòng cho mỗi agent, tra được bằng mọi định danh, không trùng, quản lý rotate | đã tách sang p-ofj47ikhk4 (vòng 9) |

## 4. Quyết định đã chốt

| Id | Quyết định |
|---|---|
| D1 | Nhận id đầy đủ hoặc tên ngắn. Id đầy đủ khớp trước; tên ngắn trùng nhiều máy thì từ chối và liệt kê id, không đoán (identity spec, quy tắc 4). |
| D2 | Ba từ trả lời mới: `unknown-machine`, `ambiguous-machine`, `this-machine`. `unreachable` chỉ còn cho máy đã biết mà chưa nối được. |
| D3 | Tên ngắn là `handle` máy kia khai trong sổ live của Identity nếu có, và tên suy từ id. |
| D4 | Phép tra tên máy nằm ở Identity, để `fleet start`, `fleet stop` và p-ofj47ikhk4 dùng lại. |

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

Identity có một hàm nhận tên gõ vào và trả về một trong bốn kết quả: một id, không biết (kèm tên các máy đã biết), trùng (kèm các id), hoặc chính máy này. Tập máy đã biết là `presence::known_machines`: máy này và mọi máy đã ghim khoá. Hàm chỉ đọc file tại máy, không gọi mạng. `fleet ask` gọi hàm trước mọi việc khác, rồi dùng id nhận được để tìm trong `usable_peers` như hiện nay.

```mermaid
flowchart LR
  T[tên gõ vào] --> R{Identity tra}
  R -->|không khớp| U[unknown-machine + tên đã biết]
  R -->|khớp nhiều| A[ambiguous-machine + các id]
  R -->|chính máy này| S[this-machine]
  R -->|một máy| P{nối được?}
  P -->|không| N[unreachable]
  P -->|có| Q[gửi câu hỏi]
```

## 7. Danh mục hạng mục / task {#tasks}

### p-oor3otdl4c {#task-fleet-ask-machine-name}

Làm §6 (D1 đến D4) trong một mảnh. Test: mở rộng `packages/identity/rust/tests/` cho phép tra, và `apps/fgos/tests/fleet_query.rs` cho lệnh; ca `gamma-abcdef` ở đó đang đòi `unreachable`, sẽ thành `unknown-machine`. Nháp lệnh kiểm: `cargo test -p fgos-identity && cargo test -p fgos --test fleet_query`.
