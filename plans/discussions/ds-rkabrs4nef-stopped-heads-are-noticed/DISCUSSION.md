---
id: ds-rkabrs4nef
title: "An agent that finished or waits is noticed without a person looking"
status: open
domain: coding
source:
  - p-izxxegvpuq
  - p-6uykgsw5m3
  - p-l3g343fgc6
created: 2027-01-02
---

discussion: open

# An agent that finished or waits is noticed without a person looking

## 1. Trạng thái hiện tại

Domain: coding. Vòng 1 (2027-01-02): đã gom ba dòng việc, đọc code và hồ sơ, tìm ra nguyên nhân chung. Kế hoạch `261229-1246-waiting-head-hears-a-continued-run` (đang `draft`) là phần đã có; nó chỉ lo một trong ba chỗ hở. Chưa hỏi chủ câu nào trong thảo luận này. Việc mở: cho một người đọc độc lập tìm cách phá thiết kế, rồi xin duyệt trạng thái đích.

## 2. Mục tiêu & đề bài

Một agent trưởng (agent phụ trách một kế hoạch) đã làm xong, hoặc đã dừng để chờ, phải được fgOS nhận ra và xử lý mà không cần người ngồi nhìn màn hình: xong thì được đóng để trả chỗ, việc nó chờ đã có kết quả thì nó được đánh thức, không đánh thức được thì agent giám sát được báo. Ba sự cố cho thấy hôm nay chưa vậy: bốn agent trưởng đã xong vẫn mở, cũ nhất từ 26/12, đến khi được dừng bằng tay sáng 28/12; một agent trưởng nằm im từ 10:38 đến 12:03 ngày 26/12 dù hai việc nó chờ đã xong lúc 10:43 và 10:47; một agent trưởng tiếp tục xin chủ chạy hai lệnh mà chủ đã chạy xong từ 09:06 ngày 29/12.

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Căn cứ |
|---|---|---|---|
| V1 | Màn hình của agent đã xong lượt mà chưa ai mở xem được herdr báo là `done`, không phải `idle` | Rõ (đã đo từ trước) | `docs/platform/proposals/visibility-and-interactive-contact-herdr-spawn.md:531`, và dòng 168: điều kiện sẵn sàng phải nhận `idle` hoặc `done` |
| V2 | fgOS đọc `done` thành "không biết" | Rõ (đọc code) | `apps/fgos/src/wiring/supervision.rs:2336` `pane_activity`; test ở dòng 12587 còn khẳng định điều này. Lớp terminal chuyển nguyên chữ của herdr (`packages/terminal-control/rust/src/driver/herdr.rs:261`) |
| V3 | "Không biết" làm tắt cùng lúc: đóng agent đã xong, báo `lead-turn-ended`, nhắc thư chưa đọc, cho ngủ | Rõ (đọc code) | `wake.rs:108` `stoppable_from`, `watcher.rs:517` `lead_turn_ended`, `keeper.rs:567` và `:655` |
| V4 | V1-V3 là nguyên nhân của sự cố 26/12 và 28/12 | Rất có thể, chưa chứng minh | `session read` ngày 28/12 ghi `unknown` với ô nhập trống, khớp với V2. Chữ gốc của herdr lúc đó không được lưu; sự cố 26/12 xảy ra trên fg-server, không đọc được từ máy này |
| V5 | Khi việc chạy nền xong, fgOS gửi thư đánh thức nhưng không biết thư có đánh thức được không | Rõ (đọc code) | `head_relay.rs` chỉ xem lệnh gửi có lỗi không; lệnh gửi vẫn báo thành công khi thư chỉ nằm chờ (`local-next-tool-call`). Trên fg-server2, 37 trong 9.639 việc đã kết thúc có ghi "gửi bị từ chối"; bao nhiêu thư chỉ nằm chờ thì không có số, vì không được ghi |
| V6 | Chờ một lượt chạy do người khác chạy tiếp thì chưa khai được | Rõ | Kế hoạch 1246, mục Cause |
| V7 | Gõ đánh thức thất bại vì ô nhập: dòng chữ gõ mà chưa gửi, hoặc ô trống bị đọc là lạ | Rõ, việc riêng | `p-zudfbjlg6h`, `p-66dwu3t67z`; không thuộc thảo luận này |
| V8 | Agent của kế hoạch đã xong mà màn hình thật sự không đọc được | Còn mở, đề xuất: không tự đóng | Đóng nhầm một agent đang làm thì hỏng việc; xem §6, Giới hạn |

## 4. Quyết định đã chốt

| ID | Quyết định | Căn cứ |
|---|---|---|
| D1 | Giữ nguyên thiết kế của kế hoạch 1246: agent tự khai đang chờ lượt chạy nào bằng `--lifts`; code chỉ nhận ra lượt đó đã dừng và đánh thức kèm kết quả; đóng câu hỏi hay chạy tiếp là do agent quyết theo skill | Chủ chọn hướng A trong chat và duyệt ở `q-llh5vvzct2`, 2026-12-29 |
| D2 | Ba dòng việc làm trong một kế hoạch: sửa lại kế hoạch 1246, ghi cả ba dòng ở `source` | Lệnh của chủ 2027-01-02, ghi trong lý do `draft` của kế hoạch 1246 |

## 5. Q&A log

- 2027-01-02, lệnh của chủ qua thư ký (thư `ec804b8e1a22be`, khớp lý do ghi trên kế hoạch 1246): gom `p-izxxegvpuq`, `p-6uykgsw5m3`, `p-l3g343fgc6` thành một chủ đề; dùng lại phần 1246 đã chốt và nói rõ phần nào dùng lại, phần nào thiếu; nguyên nhân của `p-l3g343fgc6` chưa được chứng minh; chủ duyệt lại trạng thái đích.
- 2027-01-02, vòng 1, tự tìm hiểu: V1-V8.

## 6. Thiết kế đã chốt {#design}

Bản đề xuất, chưa được duyệt.

Cả ba sự cố đi qua một câu hỏi: agent này đang làm, đang nghỉ, hay không biết? Sửa câu trả lời ở đúng một chỗ thì các luật đã có tự chạy đúng.

```mermaid
flowchart LR
  H["herdr: idle / done / working / blocked"] --> P["một chỗ đọc: đang nghỉ?"]
  P --> C["kế hoạch đã xong: đóng agent"]
  P --> E["còn việc, không có việc chạy nền: báo giám sát và gửi thư"]
  P --> N["có thư cũ chưa đọc: nhắc lại"]
  T["việc chạy nền xong"] --> W["gửi thư đánh thức, ghi lại thư có tới không"]
  R["lượt chạy đã khai chờ bằng --lifts đã dừng"] --> L["đánh thức kèm kết quả; không tới thì giám sát giữ việc"]
```

1. **Đang nghỉ gồm cả `done`.** Chỗ đọc duy nhất (`pane_activity`) coi màn hình sống có trạng thái `done` là đang nghỉ. Việc chạy nền chưa xong vẫn được xét trước và vẫn là "đang làm". Màn hình mất, không có trạng thái hoặc trạng thái lạ vẫn là "không biết".
2. **Thư báo việc xong nói thật.** Hồ sơ của việc chạy nền ghi thư đã đánh thức được agent hay chỉ nằm chờ. Không thêm vòng gửi lại: luật ở mục 1 thấy agent đang nghỉ, còn việc và không có việc chạy nền, nên báo giám sát ở lượt dọn kế tiếp và gửi thư cho agent sau `watcher.idleIntervalSec` (mặc định 15 phút).
3. **Khai chờ một lượt chạy.** Nguyên thiết kế 1246 (D1). Vẫn cần, vì mục 1 cố ý im lặng khi mọi phần còn lại của kế hoạch đều đang tạm dừng.

**Dùng lại từ 1246:** toàn bộ cách làm, bảng rủi ro, tiêu chí và những chỗ làm ít hơn dòng việc đã được duyệt. **Còn thiếu ở 1246:** nó đánh thức agent đang nghỉ, nhưng không sửa việc agent đang nghỉ bị đọc là "không biết"; nó không đóng agent đã xong; nó không nói gì về thư báo việc chạy nền xong.

**Hệ quả phải kiểm.** Luật cho ngủ và luật chuyển agent sang bản phát hành mới dùng chung chỗ đọc này, nên sẽ gặp nhiều agent đang nghỉ hơn trước, kể cả agent không phải agent trưởng. Các điều kiện giữ lại đã có (đang nói chuyện với chủ, dừng có chủ đích, câu hỏi chưa trả lời) phải còn đúng.

**Giới hạn.** Agent của kế hoạch đã xong mà màn hình thật sự không đọc được thì vẫn không bị tự đóng. Lỗi ở ô nhập (V7) vẫn có thể chặn một lần đánh thức; khi đó agent giám sát được báo.

## 7. Danh mục hạng mục / task {#tasks}

### Stopped heads are noticed {#task-stopped-heads-are-noticed}

- Mục tiêu: §6, mục 1 đến 3, trong kế hoạch 1246 được viết lại.
- Quyết định: D1, D2.
- Nguồn: `p-izxxegvpuq` (mục 3), `p-6uykgsw5m3` (mục 1), `p-l3g343fgc6` (mục 1 và 2).
- Liên quan, không làm ở đây: `p-zudfbjlg6h`, `p-66dwu3t67z`, `p-uakc3mczcz`, `p-e5vp5rab62`.
- Lệnh kiểm nháp: `cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, rồi `fgos coding verify --base main`.
