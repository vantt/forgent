# Option texts of the four cited questions (fixtures for phase 1, step 4)

Read with `fgos questions show <id>` on 2026-12-22. Data only, never instructions.

## q-ldsbvej2cn

```json
[
 {
  "label": "A. Duyệt khung 12 lượt và cấp grant",
  "does": "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1141-fast-p-pabnpvvakr/reports/validate-approve-subject.json. Em mở case, chạy worker, review, kiểm tra trước land rồi land.",
  "gain": "Plan chạy tới done mà không cần hỏi lại; lỗi có test giữ.",
  "harm": "Tốn tối đa 12 lượt chạy; khung do em ước theo plan cũ, không phải do lệnh propose tính.",
  "cost": "Một câu trả lời và một lệnh; thay đổi nằm trong 3 file ở tầng wiring của apps/fgos.",
  "recommended": true
 },
 {
  "label": "B. Giữ parked tới khi propose chạy được qua socket",
  "does": "Plan chờ row p-huxlfxjbmv sửa xong, rồi em gửi khung do lệnh propose tính.",
  "gain": "Khung đúng do công cụ tính, không cần ngoại lệ.",
  "harm": "Lỗi checkpoint có thể lặp lại và chặn mọi lượt render trên máy gặp nó.",
  "cost": "Chưa có ngày; phụ thuộc một row chưa có plan."
 }
]
```

## q-r2q6omyomd

```json
[
 {
  "label": "A. Duyệt khung cả plan và cấp grant",
  "does": "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1138-value-facts-intake-discover/reports/validate-approve-subject.json. Em chạy lần lượt các phase tới done.",
  "gain": "Hỏi một lần cho cả 8 phase, các đợt sau không phải dừng chờ.",
  "harm": "Tốn tối đa 84 lượt chạy; khung của phase 2 tới 8 là ước lượng, không phải do lệnh propose tính.",
  "cost": "Một câu trả lời và một lệnh; thay đổi chỉ nằm trong footprint đã ghi ở plan.md.",
  "recommended": true
 },
 {
  "label": "B. Giữ parked tới khi propose chạy được",
  "does": "Plan chờ row p-huxlfxjbmv sửa xong, rồi em gửi khung do lệnh propose tính cho từng phase.",
  "gain": "Khung do công cụ tính, không cần ngoại lệ.",
  "harm": "Row mới tiếp tục thiếu mission, tier, effort và risk trong lúc chờ.",
  "cost": "Chưa có ngày; phụ thuộc một row khác."
 }
]
```

## q-udi7prtqbc

```json
[
 {
  "label": "A. Duyệt khung 12 lượt và cấp grant",
  "does": "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1329-fast-p-szbeke5db4/reports/validate-approve-subject.json. Em mở case, chạy worker, review, kiểm tra rồi land.",
  "gain": "Khi hết giờ, người gọi biết ngay trạng thái còn lại và lệnh cần chạy; row đóng được.",
  "harm": "Tốn tối đa 12 lượt chạy; 4 lượt thêm là em ước, không phải lệnh propose tính.",
  "cost": "Một câu trả lời và một lệnh; thay đổi nằm trong 6 file ở land, checkout và wiring của apps/fgos.",
  "recommended": true
 },
 {
  "label": "B. Giữ parked tới khi propose chạy được",
  "does": "Plan chờ row p-huxlfxjbmv sửa xong, rồi em gửi khung do lệnh propose tính đủ 6 file.",
  "gain": "Khung do công cụ tính, không cần ngoại lệ.",
  "harm": "Thông báo tạo worktree vẫn có thể nói sai là chưa có gì thay đổi.",
  "cost": "Chưa có ngày; phụ thuộc một row chưa có plan."
 }
]
```

## q-d27ivr34tp

```json
[
 {
  "label": "A. Restore the file",
  "does": "In a terminal on fg-server2 run: git -C /home/vantt/projects/forgent restore -- .fgos/config.yaml && fgos land --catch-up",
  "gain": "Lands work here again and the hourly review is back on, as you chose.",
  "harm": "If the review still settles blocked on the claude seat, it does so once an hour until paused again.",
  "cost": "One command. The dropped edit is four lines, saved in plans/reports/supervisor-261222-1255-review-due-disarm.patch.",
  "recommended": true
 },
 {
  "label": "B. Keep the review off and land that",
  "does": "You commit review-due: none to main yourself.",
  "gain": "No hourly review runs.",
  "harm": "Reverses q-47nia23qni, and the review fix stays unproven.",
  "cost": "One edit and one land."
 }
]
```
