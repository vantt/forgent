---
id: p-wo2dtqteho
title: Khoá triết lý sản xuất phần mềm thành RUL11 trong platform-foundations, kèm anchor phrase ở tầng…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Khoá triết lý sản xuất phần mềm thành RUL11 trong platform-foundations, kèm anchor phrase ở tầng doctrine nạp-mọi-turn và một test assert nó -- để không phiên nào sau này quên mất đích phải hướng tới.

== PHÁT BIỂU (nguyên văn của người dùng, 2026-08-18, giữ làm nguồn) ==

"anh vịn vay em nói nè, em đừng ngại heavy, ở đây không có gì nặng nếu có em, chỉ là mọi việc tự nhiên trở nặng nếu em quên này quên kia, thiếu này thiếu nọ, nên không phải nó nặng mà nó tùm lum, cái gì mà em thấy nó tùm lum là phải làm cho đơn giản lại lại, gom lại, gom lại, có em thì gom hết 1000 files em cũng làm được. mục đích của chúng ta luôn hướng tói hình dạng cuối cùng là clear boundary, contract rõ ràng, thay đổi được và biến hình dễ, không chấp vá."

== CHƯNG THÀNH LUẬT ==

RUL11 (đề xuất, chốt lời văn lúc làm):

"Không có việc nặng, chỉ có việc tùm lum. Một việc trở nặng vì thiếu và quên chứ không vì bản chất nó lớn; nên 'nặng' là chẩn đoán sai, tên đúng của nó là TÙM LUM. Thấy tùm lum thì gom lại, gom tới khi hết -- quy mô không bao giờ là lý do miễn trừ. Đích của mọi lần gom là một hình dạng duy nhất: ranh giới rõ, contract tường minh, đổi và biến hình dễ, không chắp vá."

Anchor phrase (giữ trên MỘT dòng không xuống hàng, để tìm theo dòng khớp được): khong phai no nang ma no tum lum

== VÌ SAO LÀ LUẬT CHỨ KHÔNG PHẢI GHI CHÚ ==

Vì nó đã có bằng chứng đắt bằng tiền thật ngay trong phiên sinh ra nó. tsk-2uf-1 bản đầu được thiết kế là "thêm cờ --work vào executeExecutorCli" -- tức thêm cửa thứ mười một vào một đống mười cửa rời rạc, rồi tự trấn an bằng chữ "additive". Người dùng bắt đúng chỗ đó. Đo lại thì src/runner/dispatch.mjs là 2204 dòng chứa SÁU concern tách bạch được mà không có ranh giới nào giữa chúng, riêng phần config + 7 hàm validate*Shape đã chiếm 794 dòng (36%). Không có luật thì phiên sau lại "additive" tiếp, và mỗi lần additive là một lần tùm lum thêm.

Bằng chứng thứ hai, độc lập: bin/fgos.mjs 4201 dòng -- CLAUDE.md của chính repo đã ghi nhận GitNexus KHÔNG index nổi file này (tsk-38h: zero indexed Function symbols ngay sau một lần reindex sạch). Tức sự tùm lum đã đủ nặng để làm hỏng chính công cụ đọc-hiểu code của dự án.

== VIỆC CỤ THỂ ==

1. Thêm RUL11 vào mục "Business Rules" của docs/specs/platform-foundations.md, cùng khuôn RUL1-RUL10 (một câu, có mã, có nguồn). Ghi cả nguyên văn phát biểu gốc ở mục "Lịch sử quyết định" của file đó -- luật là bản chưng, nguyên văn là nguồn.
2. Đưa anchor phrase vào tầng doctrine nạp-mọi-turn (AGENTS.md), vì RUL9 đã bắt buộc: "Tầng doctrine nạp-mọi-turn tuân ba quy tắc: placement test một câu; transport đi kèm mệnh lệnh; MỖI RULE CÓ ANCHOR PHRASE ĐƯỢC CHECK TỰ ĐỘNG ASSERT". Giữ ngắn, đi kèm mệnh lệnh (không phải khẩu hiệu suông).
3. Viết test assert anchor phrase tồn tại ở CẢ HAI chỗ (platform-foundations.md và AGENTS.md). Đây là phần làm luật "dính" -- không có nó thì RUL11 vi phạm đúng RUL9.
4. Kiểm trước khi làm: hiện KHÔNG có test nào assert anchor phrase cho RUL1-RUL10 (đã quét test/, chỉ có test/docs/decisions-corpus-retired.test.mjs nhắc tên file). Nên hoặc test này mở đường cho cả bộ, hoặc phải nói rõ vì sao chỉ RUL11 có -- không để mâu thuẫn im lặng với RUL9.

== RANH GIỚI ==

- Đây là THÊM một luật, không sửa luật đã khoá. Không đụng RUL1-RUL10.
- Không biến nó thành khẩu hiệu: luật phải kiểm được (anchor + test), đúng khuôn RUL9 đòi.
- Không mở rộng sang việc gom thật -- việc gom là tsk-2uf-1 (dispatch) và item khảo sát các mảng còn lại.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-7u7
old status: blocked
kind: bug
deps: none
refs: none
