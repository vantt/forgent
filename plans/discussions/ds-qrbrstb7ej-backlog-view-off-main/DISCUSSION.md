---
id: ds-qrbrstb7ej
title: "Backlog view off main: any head closes its own work, and nothing waits for a rendered file"
status: open
domain: coding
source:
  - p-e5hfbk7yuj
created: 2026-12-31
---

discussion: open

# Đưa bản in backlog ra khỏi main

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-31). Advisor đã xem lại bước 3 ([báo cáo và cách shaper xử lý từng điểm](advice-step-3-readers-without-fgos.md)). Khuyến nghị mới của shaper: main vẫn có bản chụp chỉ để đọc, ghi rõ giờ, vài lần
mỗi ngày; chưa làm nhánh riêng. Điều này sửa lựa chọn "Đưa hẳn ra khỏi main" (`q-co5uyda6us`), nên chờ owner quyết ở Q2 (`q-bvmh6ccfrn`), câu này thay Q1 (`q-p7sgdm4qmw`).

Không chờ Q2: bước 1, và chữ mô tả vào kho (mọi phương án của Q2 đều cần).

## 2. Mục tiêu & đề bài

Khi một agent làm xong việc, nó phải tự đóng được việc đó, trên bất kỳ máy nào, trong vài giây, từ trong sandbox của nó. Hôm nay việc đóng đi qua `fgos backlog checkpoint`: lệnh này in lại
các tệp backlog từ kho dữ liệu rồi ghi chúng lên main, nên nó giữ lượt ghi main, một việc lỗi chặn mọi việc khác, và máy kia không in được việc mới tạo ở máy này. Kho dữ liệu đã là sự thật;
tệp chỉ là bản in. Thiết kế phải làm cho bản in đúng là bản in: hỏng hay chậm thì chỉ người đọc thấy bản cũ, không việc nào phải chờ. Quy trình (khi nào đóng, ai quyết) ở văn bản hướng dẫn;
code chỉ cho công cụ nhanh và giữ các điều không được sai.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Đề xuất hoặc bằng chứng |
|---|---|---|---|
| 1 | Chữ mô tả của một việc (vì sao, xong khi nào, ghi chú) nằm ở đâu | đề xuất, gộp vào Q2 | Đề xuất: nằm hẳn trong kho; tệp của việc thành bản in, như bảng backlog. Đổi D24 của ds-3in4yb5thk (chữ ở markdown), chỉ với việc trong backlog |
| 2 | Plan và discussion | đề xuất | Chữ vẫn ở main. Chỉ các dòng in từ kho rời main: `status`, `lead`/`planner`, `host`, cột trạng thái của bảng phase. `source`, `keepOpen`, `footprint` do người viết plan ghi, ở lại |
| 3 | Đóng một plan và các việc nó đóng | đề xuất | Một lần ghi kho duy nhất, cùng thành công hoặc cùng bị từ chối, tại `fgos backlog set plan:<dir> --status done`. Hôm nay việc chỉ đóng ở checkpoint sau đó |
| 4 | Ai đăng bản in | đề xuất | Bất kỳ máy nào, theo nhịp hẹn giờ có sẵn của keeper; agent không phải gọi. Mỗi máy một lượt đăng, các lần ghi gần nhau gộp lại |
| 5 | Hai máy cùng đăng | đề xuất | Bản in mang theo vị trí kho đã đọc (số thứ tự của từng máy ghi). Chỉ đăng đè khi vị trí của mình bao trùm bản đang có; nếu không thì bỏ, nhịp sau đăng lại. Nhờ vậy bản cũ không đè bản mới |
| 6 | Một việc có dữ liệu lỗi | đề xuất | Vẫn in, kèm dấu cảnh báo ngay trên việc đó. Không việc nào làm hỏng cả lô |
| 7 | Công cụ không có fgOS sửa tay một tệp | **chưa rõ** | Trên main không còn dòng trạng thái để sửa. Đề xuất nếu còn bản chụp: so với bản chụp trước trên main, thấy sửa tay thì báo tên tệp, không tự nhập; `fgos backlog import` là cửa nhập |
| 8 | Chỗ quyết định còn đọc tệp | rõ | `citing_of` (đóng việc, ghim máy, kiểm ý định), `backlog_row_path` và `has_done_when` (nhận việc), `plan_texts` (tên head tìm ra plan), `head_session/start.rs:558`. Bước 1 phải chuyển hết phần trạng thái sang kho |
| 9 | Agent và công cụ không dùng fgOS đọc backlog bằng cách nào sau bước 3 | **chờ owner, Q2** | Đề xuất: bản chụp trên main, gồm bảng backlog, tệp từng việc và dòng trạng thái. AgentKit trong repo đọc và ghi `status:` của `plan.md`. Nếu chỉ có nhánh riêng: trên main sẽ không còn trạng thái, bảng backlog, và nội dung việc nếu Q1 chọn chuyển vào kho. Vẫn đọc được bằng git ở nhánh riêng, nhưng phải biết nhánh đó. Có thể đổi hướng bước 3 |

### Đã kiểm trong vòng 1

| Điều | Kết quả |
|---|---|
| Phát hiện 5 của row (chỉ supervisor và secretary được chạy) | Đã sửa ngày 2026-12-28, `f57137c2a6`: shaper, planner, lead cũng được. Spec work-state §1a còn ghi cũ |
| Vì sao máy kia không in được việc mới | Sự kiện `work-item.created` không có trường nào cho chữ mô tả; chữ chỉ ở tệp chờ trên máy tạo |
| Kho tới máy kia mất bao lâu | p50 0,64 giây, p95 1,46 giây (`fgos store status`, 100 lần đo) |
| Cỡ chữ của một việc | trung vị 1,3 KB, p95 2,9 KB, lớn nhất 9,8 KB trên 2.082 tệp. Kho tự cắt gói lớn (store spec §10) |
| Commit lên main trong 7 ngày | 2.545, trong đó checkpoint 215 và sửa chữ của việc trong backlog 98 |
| Liên kết markdown trỏ tới tệp của việc | 289 (288 trong `plans/`, 1 ở chỗ khác) |
| Phụ thuộc vào git | Lúc khảo sát, kho ở fg-server không đẩy được lên git khoảng 15 giờ (`p-d7sfq3qsvm`, đã báo supervisor) mà đường nối hai máy vẫn chạy. Bản in đăng qua git sẽ cũ đi trong lúc như vậy, nên không việc gì được chờ nó |
| Chủ của phần này | `work-item` giữ kho việc và bản in, `git` giữ cổng đẩy nhánh (`fgos coding authority locate`). Không cần component mới |

### Chưa kiểm

- Quyền đẩy một nhánh riêng lên origin từ nhịp của keeper.
- Mọi skill và script còn đọc `plans/backlog.md` (tìm thấy trong skill secretary, supervisor, planning và lời mở đầu của mọi head).
- Thời gian in lại toàn bộ hơn 2.000 việc.

## 4. Quyết định đã chốt

Chưa có D-ID nào của discussion này. Khung kế thừa: owner chọn "Đưa hẳn ra khỏi main" ngày 2026-12-31 (`q-co5uyda6us`), gồm ba bước và nhánh riêng cho bản in.

## 5. Q&A log

- 2026-12-31, vòng 1. Mở từ row `p-e5hfbk7yuj`. Shaper khảo sát, viết đề xuất đầu, hỏi Q1.
- 2026-12-31, vòng 2. Owner: "cần nhờ advisor lại chổ này ở Bước 3, vì giờ anh chợt nhớ là các agent khác nếu không dùng hệ của chúng ta sẽ không đọc được đúng không". Shaper: đúng, trừ khi biết đọc nhánh riêng; đã nhờ advisor xem lại bước 3.
- 2026-12-31, vòng 3. Advisor: nhánh riêng cộng bản chụp trên main. Shaper kiểm lại, đo khoá (ghi tệp thuần p50 5,9 giây), bỏ nhánh riêng khỏi khuyến nghị, hỏi Q2 thay Q1.

## 6. Thiết kế đã chốt {#design}

Chưa chốt. Bản dưới đây viết ở vòng 1 cho phương án nhánh riêng; điểm 3, 4 và sơ đồ sẽ viết lại theo câu trả lời Q2.

1. **Kho là sự thật cho mọi thứ về một việc**, kể cả chữ mô tả. Thêm, sửa, đóng việc là một lần ghi kho, không chạm git, không giữ lượt ghi main.
2. **Đóng plan đóng luôn việc của nó** trong cùng lần ghi đó.
3. **Bản in là một nhánh riêng**, dựng ngoài main checkout từ một phiên bản của kho, đẩy bằng so sánh rồi thay. Không ai sửa tay nhánh này.
4. **Main chỉ còn chữ của plan và discussion**, không còn dòng trạng thái, không còn bảng backlog.
5. **Xoá theo**: `fgos backlog checkpoint`, khoá `work-item-checkpoint`, tệp chờ của việc mới, sổ in theo máy `work-render.json`, vòng giữ lại plan, việc chuyển tệp vào kho lưu trữ, phần nhập ngược từ tệp của việc.

```mermaid
flowchart LR
  A[Agent trên máy bất kỳ] -->|add, set, link| S[(Kho trên máy)]
  S <-->|khoảng 1 giây| T[(Kho trên máy kia)]
  S --> Q[fgos backlog show, query]
  S -->|theo nhịp, gộp| V[Nhánh bản in trên origin]
  V --> R[Người đọc trên web, công cụ ngoài]
  M[main: chữ của plan, discussion, code] --- A
```

Chờ thêm: footprint widen đang đi nhờ checkpoint để vào `plan.md`. `footprint` là chữ của plan nên cần một đường lên main khác; đưa vào vòng 2.

## 7. Danh mục hạng mục / task {#tasks}

Nháp theo ba bước owner đã chọn; tiêu chí và lệnh kiểm viết ở vòng sau.

### Bước 1: quyết định đọc từ kho {#task-decide-from-record}

Chuyển phần trạng thái của các chỗ ở §3 dòng 8 sang kho; đóng plan và việc trong một lần ghi; checkpoint chạy theo nhịp keeper.

### Bước 2: chữ mô tả vào kho {#task-text-in-record}

Theo Q1. Bỏ tệp chờ và sổ in theo máy.

### Bước 3: bản in ra nhánh riêng {#task-view-branch}

Đăng nhánh bản in, một commit gỡ phần in khỏi main, xoá checkpoint và các phần ở §6 điểm 5.
