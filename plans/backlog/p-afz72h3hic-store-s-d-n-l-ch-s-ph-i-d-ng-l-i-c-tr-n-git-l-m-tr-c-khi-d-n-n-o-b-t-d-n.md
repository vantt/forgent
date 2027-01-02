---
id: p-afz72h3hic
title: "Store: sổ đã dọn lịch sử phải dựng lại được trên git (làm trước khi dự án nào bật dọn)"
status: proposed
area: store
workType: task
created: 2026-12-27
createdBy: agent:claude-xcsv@fg-server2
---

# Why

Một sổ đã dọn mà được cấu hình lưu lại trên git thì hiện bị bỏ qua với cảnh báo store-ledger-pruned: không có bản trên git, máy chỉ sync qua git không nhận được nó. Đây là phần còn thiếu của tiêu chí bắt buộc số 11 (tình huống N5) trong plans/261226-1756-store-fast-front; chủ dự án chấp nhận hoãn ngày 2026-12-27, làm sau khi release Store.

# Done when

Bật git lại cho một sổ đã dọn thì git nhận được mốc dọn, trạng thái tại mốc và phần sự kiện sau mốc; một máy chỉ đọc từ git dựng lại đúng trạng thái; máy chạy bản cũ không hiểu nhầm sổ bị mất phần đầu; có test cho cả ba.

# Notes

Không bật dọn lịch sử (retention) ở dự án nào trước khi việc này xong. Đường sync trực tiếp đã gửi được mốc và phần sau mốc; phần thiếu nằm ở lưu trữ git (packages/store/rust/open/src/transfer.rs, pruned_off_durable).
