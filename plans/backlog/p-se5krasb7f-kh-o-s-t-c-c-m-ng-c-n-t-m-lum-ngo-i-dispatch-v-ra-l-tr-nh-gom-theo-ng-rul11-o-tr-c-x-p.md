---
id: p-se5krasb7f
title: Khảo sát các mảng còn tùm lum ngoài dispatch và ra lộ trình gom, theo đúng RUL11 -- đo trước, xếp…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Khảo sát các mảng còn tùm lum ngoài dispatch và ra lộ trình gom, theo đúng RUL11 -- đo trước, xếp hạng theo đau thật, gom từng mảng một, không đại tu một lượt.

== ĐÃ ĐO, KHÔNG PHẢI CẢM GIÁC ==

Toàn bộ src/ + bin/ là 33.392 dòng .mjs. Tám file lớn nhất chiếm ~15.500 dòng, tức khoảng 46% codebase nằm trong 8 file:

  4201  bin/fgos.mjs
  2204  src/runner/dispatch.mjs        <- ĐÃ CÓ CHỦ: tsk-2uf-1 đang gom
  1996  src/setup/registrations.mjs
  1534  src/runner/loop.mjs
  1471  src/state/store.mjs
  1447  src/runner/merge.mjs
  1369  src/runner/worktree.mjs
  1278  src/cli/command-registry.mjs
  1027  src/intake/plan.mjs

== ỨNG VIÊN SỐ MỘT, ĐÃ CÓ BẰNG CHỨNG ĐAU THẬT ==

bin/fgos.mjs, 4201 dòng -- gấp đôi dispatch.mjs, và là entry point của toàn bộ CLI.

Bằng chứng nó ĐÃ gây hại, không phải suy đoán: CLAUDE.md của chính repo ghi rằng GitNexus KHÔNG index nổi file này -- "tsk-38h — confirmed on bin/fgos.mjs, 5000+ lines, zero indexed Function symbols even immediately after a fresh reindex", và đó là một cơ chế KHÁC với staleness. Tức file đã tùm lum tới mức làm hỏng chính công cụ đọc-hiểu code của dự án, và mọi impact-analysis chạm vào nó đều mù.

Đây cũng là lý do phải làm SAU tsk-2uf-1 chứ không song song: tsk-2uf-1 sẽ tạo ra khuôn mẫu gom (tách module theo concern + giữ file cũ làm barrel re-export để importer không đổi dòng nào + verify có vế đếm dòng chứng minh việc gom đã thật sự xảy ra). Có khuôn rồi mới nhân bản, đừng phát minh lại ở từng mảng.

== VIỆC CỦA ITEM NÀY ==

1. Với mỗi file trong danh sách trên (trừ dispatch.mjs đã có chủ): đếm số concern tách bạch được, giống cách đã làm cho dispatch.mjs (liệt kê hàm theo dòng, nhóm theo mối quan tâm, tính % dòng của nhóm lớn nhất). Đây là số đo, không phải ý kiến.
2. Xếp hạng theo ĐAU THẬT chứ không theo số dòng. Tín hiệu đau được chấp nhận: công cụ hỏng trên nó (như GitNexus với bin/fgos.mjs); nhiều item lịch sử phải sửa cùng file vì lý do không liên quan nhau; test file phình theo (test/runner/dispatch.test.mjs 175K là một dấu hiệu); footprint chồng lấn lặp lại giữa các item.
3. Ra lộ trình: mỗi mảng một item riêng, có thứ tự, dùng chung khuôn gom của tsk-2uf-1. KHÔNG gom nhiều mảng trong một item.
4. Nêu rõ mảng nào KHÔNG nên gom và vì sao -- một file lớn mà chỉ có một concern (ví dụ một bảng dữ liệu, một registry khai báo) thì không phải tùm lum, và gom nó là chắp vá kiểu ngược.

== RANH GIỚI ==

- Item này KHÔNG gom gì cả. Nó đo, xếp hạng, và đẻ ra các item con có thứ tự. Trộn khảo sát với thi công là đúng thứ RUL11 cấm.
- KHÔNG đụng src/runner/dispatch.mjs -- tsk-2uf-1 đang sở hữu.
- Phải chạy SAU khi tsk-2uf-1 xong, để có khuôn mẫu thật mà nhân bản thay vì mỗi mảng tự nghĩ một kiểu.

== NGUYÊN TẮC DẪN ĐƯỜNG (RUL11) ==

khong phai no nang ma no tum lum -- thấy tùm lum thì gom lại, gom tới khi hết; đích luôn là ranh giới rõ, contract tường minh, đổi và biến hình dễ, không chắp vá.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3wl5
old status: blocked
kind: bug
deps: tsk-2uf-1
refs: none
