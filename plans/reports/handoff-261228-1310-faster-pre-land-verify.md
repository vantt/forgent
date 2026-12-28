# Bàn giao cho bên store: rút ngắn verify trước land (p-ly3lpnt4xk)

Gửi: nhóm đang làm Store và bộ chia việc. Làm sau việc checkpoint chậm (p-tzxd6f6fde), vì checkpoint đang giữ slot merge.

## Số đo

Nguồn: `.fgos/runtime/test-affected-runs.jsonl` của máy chính, 84 lần `coding test` từ 26/12 đến 13:00 ngày 28/12.

| Phần | Tổng giờ | Trung vị mỗi lần | p75 | Lớn nhất |
|---|---|---|---|---|
| Test Rust | 21,2 | 811 s | 1513 s | 3724 s |
| Chờ lượt build (tính riêng) | 5,6 | 0 s | 67 s | 3642 s |
| Test Node | 4,4 | 125 s | 237 s | 873 s |

- Test Rust chiếm khoảng hai phần ba. Trong 74 lần có chạy cargo, tỉ lệ giờ CPU trên giờ đồng hồ có trung vị 3,4 trên
  máy 24 lõi. Chưa chứng minh nguyên nhân; nghi là `cargo test` chạy lần lượt từng file test.
- Chạy lại vì test chập chờn: 19 lần, tổng khoảng 0,5 giờ. Hay gặp nhất: `supervision_verbs`, `backlog_add`,
  `questions_head`, `fgos-mailbox`.
- Test Node chỉ chiếm khoảng 14%, nên hoãn thêm test Node nặng không lợi bao nhiêu.

## Đề xuất, theo thứ tự

1. **Thử bật nextest bằng cấu hình, không sửa code.** Commit `1a1f98fdb0` (27/12, có trong release đang chạy) đã cho
   khai `verify.tests.rust.run`, `results: junit`, `report`. `.config/nextest.toml` đã có, `cargo-nextest` đã cài trên
   máy chính. Project này chưa đặt ba khoá đó. Đo cùng một tập test trước và sau. Rủi ro: chạy song song có thể làm lộ
   test dùng chung trạng thái và tốn thêm bộ nhớ. Chưa đo mức lợi.
2. Main đổi thì chỉ chạy lại phần bị ảnh hưởng (mục tiêu của p-ly3lpnt4xk).
3. Sửa test chập chờn ở bốn chỗ trên.

## Ghi thêm

- Ngưỡng hoãn test Node nặng (`DEFER_OVER_SECONDS = 20.0`, `domains/coding/rust/src/test/select.rs`) là con số tổ chức
  muốn chỉnh nhưng đang nằm trong code.
- Thay đổi chỉ ở văn bản luật vẫn kéo test Rust của nhiều crate, vì bộ luật được nhúng vào binary
  (`packages/agent-context-engine/shipped/core-rules.json`).
