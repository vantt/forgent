---
id: p-wd7n3hbimn
title: "Thảo luận: skillMap nhận nhiều pha cho một stage, phương án B"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

D16. Item thảo luận, KHÔNG phải item thi công, và KHÔNG thuộc cây tái cấu trúc vòng đời trước planning. Vấn đề: skillMap là một stage một skill kiểu string, nhưng stage planning thực tế chạy hai skill nối tiếp, và đứa được đăng ký không phải đứa gọi engine verb: fgos-validating mới là đứa gọi, xem SKILL.md dòng 97-103 và 242-249. Sau khi cây kia xong, planning là stage duy nhất còn nói dối. Căn cứ cho B không phải sở thích: priority #2 trong AGENTS.md đã ra luật stage/skill phải chia nhỏ, mịn, mỗi mảnh park/tiến độc lập, mà phương án A không làm được vì validating park thì cả stage park. Ba điều kiện nếu làm B: chỉ dùng cho quan hệ chuỗi-pha chứ không cho quan hệ gọi-helper; chỉ tuần tự, song song ở lại trục item vì children cộng fanout cộng footprint conflict đã an toàn sẵn; và phải có dấu mốc hoàn thành pha, nếu không driver chạy lại pha 1 và đẻ con trùng, hiểm hoạ đã ghi ở fgos-validating SKILL.md dòng 248. Dấu mốc đó đã có sẵn: gate record mang tên pha trong view.gates. Câu để quyết khi nào đủ chín: có bao giờ muốn dừng, resume, hoặc báo cáo tại ranh giới giữa hai pha không.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-15u
old status: todo
kind: design
deps: none
refs: docs/history/discover-stage-graph-and-skill-layering/DISCUSSION.md#task-multiphase-skillmap
