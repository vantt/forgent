# Rà backlog chưa làm (2026-12-05 15:45)

Phạm vi: 251 dòng `proposed` không nằm trong plan 1306, 2320 hay 0611 (66 P1, 117 P2, 68 P3 trừ đi các dòng đã có plan giữ).

Em xếp nhóm theo tiêu đề và vùng của từng dòng. Em chưa mở từng file dòng, nên các dòng ghi "cũ / xong?" cần được kiểm từng dòng trước khi đóng.

## Tóm tắt

| Nhóm | Số dòng (xấp xỉ) | Có thuộc diện "ổn định / tốc độ" không | Đề xuất |
|---|---|---|---|
| 1. Chạy unit / executor | 25 | Có | Plan A1 |
| 2. Release và land | 11 | Có | Plan A1 |
| 3. Nhiễu supervisor và cửa của các head | 16 | Có | Plan A1b, hoặc gộp vào A1 |
| 4. Tốc độ và tài nguyên (build, RAM, đĩa) | 15 | Có | Plan A2 |
| 5. Test chập chờn | 12 | Có | Plan A2 |
| 6. Cài đặt và chạy nhiều máy (dự án khác dùng fgOS) | 10 | Có, và phục vụ trực tiếp mission #1 | Plan A3 |
| 7. Bảo mật / confinement | 11 | Ranh giới tin cậy, cần anh duyệt | Thảo luận |
| 8. Đa nền tảng (macOS / Windows) | 10 | Một phần (CI advisory mới có 2 leg đỏ) | Thảo luận |
| 9. Hình dạng plan và quy trình | 10 | Nhỏ, giảm ma sát | Gộp dần |
| 10. Refactor / đổi tên / chuyển sang Rust | 26 | Không (RUL104: chỉ "tốt hơn", nhưng đây là việc lớn) | Draft |
| 11. Tính năng / hướng mới | 45 | Không | Buổi thảo luận hướng |
| 12. Vệ sinh tài liệu và script | 10 | Nhỏ | Làm kèm |
| 13. Cũ, trùng hoặc có thể đã xong | 33 | — | Đóng hoặc gộp sau khi kiểm |

## 1. Chạy unit / executor → A1

- Dưới một nửa số lượt chạy unit thành công, và failover không tới được đường chạy còn tốt: p-ufhofv22m3
- `--writes` chỉ giữ flag cuối, nên sửa đổi của worker bị bỏ sót: p-45ttz25w25
- `--sync` làm mất thay đổi config của trunk: p-z5swnbvzm2
- Retry làm mất file thuộc phạm vi hoặc ứng viên: p-pkznweczr4, p-2bkxg66zki
- Ghế chạy treo hoặc dừng sai:
  - pi 402: p-h4iivn52op
  - banner của codex: p-hmgeirtvfb
  - prompt trust của claude: p-ate7pcs23w
  - codex dừng ở "Continue?": p-cf1280a6
  - herdr không khởi động: p-d2dc4f2e
  - mất foreground: p-4bkfiw7d3j
- Lỗi tên công cụ "bash" khiến agent fail: p-xd3yfovkgm
- Worker không build hoặc test được:
  - claude-cli-bwrap bị chặn cargo/node: p-or42hivv6m
  - seat sandbox không chạy được Node test: p-dkkodseo63
- Chờ gia hạn credential tới khoảng 90 giây: p-i2nsdjgwuz
- Bảng model cũ: p-xfydaawll4, p-fgi5l7xhzn, p-oimxdmixfn
- deepseek trên pi dừng khi brief dài: p-atqxw6gly4
- Config pin, bind và decide đọc lệch nhau: p-l342hyqutt, p-wqmjucpx44, p-lqjyc7umub, p-c3a41d07
- Lỗi lặt vặt của probe-account và login copies: p-d3vxsgz6to, p-zyxiffe2kh, p-h2bwtllngz

## 2. Release và land → A1

- Release run cài nhầm v0.1.0: p-qejablaj6w. Dòng p-7bpw76lws4 trùng nguyên nhân này.
- Ticket release kết thúc ở trạng thái runner-gone: p-sh2geqn5zz
- Mỗi lần release check để lại một checkout: p-yzt2tjdtfi
- mutation-census gây conflict ở hầu hết các lần land: p-avjhx3gxas
- Kết quả release check không nêu tên test hỏng: p-zqhl44dv3e
- Gate land bỏ qua cargo test: p-sejldapfcy
- Mỗi lần nới footprint thành một commit trên main, góp phần làm main land liên tục: p-a5m3ezs4v4
- Hai quyết định fgctl còn chờ anh: p-yfpixqfmdq, p-xagoeec2i4
- Kiểm tra sau release thật: p-47dtc3qfi5

## 3. Nhiễu supervisor và cửa của các head → A1b

- Review hằng giờ trên gemini lỗi ở mọi lần chạy: p-vxklimatrs
- Unit review không đọc được hàng đợi: p-k264v7n6an
- Có khoảng 116 lần wake mỗi ngày vì session-no-result: p-ogziciqtrb
- Wake cho các kind có action là none: p-du3gbevrs5
- Không gõ hay mail vào lead được: p-rruuyqwz3o
- Không có cửa nào đưa draft lên ready: p-ufv3u65p3s
- Planner hoặc shaper từ chối với discussion-not-found: p-7voq66pfrn, p-ucnc6j52qk
- Quyền của shaper: p-a6uqmeqbvs, p-6ock5utzfd
- Lane rảnh nhưng supervisor không tự mở planner: p-x27xexadzk
- Miu rotate mỗi 1–2 giờ mà không rõ lý do: p-lkbkcthzmi
- session stop làm mất cờ: p-i3wtdpfeyk
- seat-binding chọn gemini cho Miu: p-sozeraj6zq, p-v2x355vbgr

## 4. Tốc độ và tài nguyên → A2

- Build một lần cho land và release: p-vyzy7isj3z
- CI build lại Rust từ đầu: p-s7lnni5443
- Head không chạy được bộ test đầy đủ, nguồn của khoảng 45 câu hỏi "hands": p-uagjwlfowo
- Hết RAM làm sập systemd hoặc giết head: p-qetjbjkmwr, p-2jadgugfkp
- Số head và worker theo năng lực đo được của máy: p-kvqp2ih4mf
- Đo thời gian của một plan đi vào đâu: p-mqxnwwhnf4
- Thời gian test và số lần gọi:
  - loop.test 490 giây: p-xzc4voe4zh
  - spawn host/git nhiều lần: p-eiwz6yypdg
  - bin/fgos.mjs nạp 211 module cho mỗi lần gọi: p-7kxvzimrbp
- Đĩa: thư mục `.fgos/assignments` không bao giờ bị xoá: p-tslryr3buq
- Quota /tmp (EDQUOT): p-q7rjys3wgu
- Doctor quét file run không giới hạn kích thước: p-vev2ruylen
- Chẩn đoán chờ của git inspect: p-7ww4jlg745
- Đo gate sau release: p-gjurdvd6a7

## 5. Test chập chờn → A2

p-wwegrs5c6e, p-tgzw6xmsru, p-x2ta6ba5aj, p-gzi4phphm5, p-k4tf5aerpc, p-lkankv25yz, p-mepuhdcxuy, p-2ti4sg4kph, p-5d2e1c9a, p-3cqqsdefmb (mất pipe exec-error), p-6ewcirmom5 (CI chưa lặp suite để bắt race), p-qkrdwo5xj6 (job nightly đỏ).

## 6. Cài đặt và chạy nhiều máy → A3 (mission #1)

- fgctl init trong clone tạm cài timer thật: p-g3btj3bpqc
- Không init được clone mới của một repo đã dùng fgOS: p-7lbid77g4g
- Năm lỗi khi nâng cấp design-lap: p-lndtbwbjjl
- Worktree ngoài main không tìm thấy bản cài: p-4vd4wcbl5d
- fgOS và AgentKit ghi đè registration của nhau: p-bssnrehp7e, p-7eb9e65b
- doctor --fix kiểu tất cả hoặc không có gì: p-68be2ae3
- Timer phụ thuộc host: p-vhofak3qik
- Dọn config toàn cục trên fg-server và design-lap: p-gd4clo7tkn
- Lỗi khi HOME là một repo git: p-zoy4wbg5xx

## 7. Bảo mật / confinement (cần anh duyệt ranh giới)

p-8da4b370 (lệnh trong config pull về chạy mà không ai duyệt), p-x4qeqdvfl5, p-nqftk5hypy (gate land chạy code của nhánh mà không có confinement), p-fimvrao5qk, p-oqs75qwyco, p-qdjkc4ltoe, p-vukyn5cg3p, p-4vjneux6wv, p-ti7prrwace, p-auqwzzpp4x, p-ufgicxjfij.

## 8. Đa nền tảng

p-ffz65fjo6u (Windows, ưu tiên cao từ 11-13), p-jjusaqtge3, p-zsy3fmbcpd, p-255ethjzzt, p-j3hk6ybfvs, p-2bs36vzzlc, p-pjc36yau3r, p-4qbpdv2cfw, p-ychq22hffn, p-gu5u2zrj35.

## 9. Hình dạng plan và quy trình

p-56oslt7ejt, p-f367pplkhu, p-g7yn3j7q4x, p-ivmvh7y2hf, p-hzs2roh4y3, p-bck5j3zmu5, p-5iq6tnsjdl, p-u45wrvmnre, p-2wb2lfgky3, p-lkzx3oygy4.

## 10. Refactor / đổi tên / chuyển sang Rust (để draft)

p-2qle2tjflb, p-kkkgpg6dzc, p-6ectcp6jyg, p-qu6inz54uz, p-bmrmckasdn, p-lfvyehvvx7, p-3kjg52xfaa, p-c6au2dlxpt, p-4vrkzdsrop, p-5tpnkvzorq, p-eoxnl7prii, p-fzuhplcgan, p-ppwz4ticiu, p-tvwy24txpj, p-xpc327btjz, p-09351985, p-rk25cfw4ct, p-kyen4k2k7z, p-265qfonr5w, p-welrqxgcsc, p-7y75kf54rh, p-l5qm6qo5zu, p-3sy6timboa, p-w7xxmhttze, p-nnbfsrxcss, p-bjmoxexuwi.

## 11. Tính năng / hướng mới (buổi thảo luận)

- Gateway cluster và event bus: p-i33nf2avje, p-ond3qatb7k
- Pipeline từ backlog tới ready, work item, triage 298 item: p-xz3rns7o52, p-xnycgqbmkn, p-28dd950c
- Context engine: p-yrhsr6wf7v, p-oisgk74z6a, p-pwk2jfpvqv, p-6tmbvyt2zx
- Verification / eval: p-wrohrsasnp
- Component authority, nhóm lớn: p-54zqhvv3rd, p-2lb5zjj7wq, p-peokivdmox, p-glsrogszi7, p-gyn72duyeg, p-jue66ckosx, p-kconyfduxm, p-umgnowaomw, p-43k6sgxn66, p-5t2dc4k7va, p-yd2a2j6ruy, p-f5cdjbk5lq, p-xtgvunuvxy
- Workflow, milestone và consent: p-3u7ntmlhyz, p-djznnfrbbe, p-lwdpukgwhd, p-shtdt7wpfh, p-tqbcrown4m, p-uz3hc7gz37, p-e2leza4slj, p-at4duwbwe3
- Supervision mới: p-r3qqgwtcai (merge queue), p-sdwybf7yre, p-wgbzcazoak, p-j6xjp7vyzm, p-ufct7fpugf
- Executor và chi phí: p-auypprszfz, p-24dxhwq7zr, p-gd3rm7rbvw
- Observe: p-wyxefmikmt, p-sx2aps3heh, p-opi2umm5iy, p-2la4xozwby, p-3xlj2ihxxu
- Mailbox: p-whvn2fgyep, p-nxr47yacrc
- Khác: p-ed6pdv7kgn, p-ltwb2h3k6s, p-32aibvgmma, p-w26qcthj37

## 12. Vệ sinh tài liệu và script

p-bazzipipk5, p-kit7zjkw55, p-slv7twfhtz, p-bv4xcs2xdl, p-ibsx7yqgzw, p-ftn2uvbz6i, p-yd5xulzrqm, p-vhbgs3rtva, p-z5cxep5x6h, p-bjxsvxtrhk.

## 13. Cũ, trùng hoặc có thể đã xong (kiểm từng dòng rồi đóng)

- Chắc chắn đã xong: p-ban7xykmtf. Probe real-forge PASS ngày 12-04, xem `plans/reports/supervisor-261204-1227-event-store-real-forge-probe.md`.
- Trùng:
  - p-7bpw76lws4 trùng p-qejablaj6w.
  - p-srf5nqbodo và p-52uy2agwoq trùng với các tier stabilize đã chạy.
- Có thể đã được thay thế:
  - p-r4u2ewexvn: Miu và rotation đã có.
  - p-xnu3jnds2u, p-xdgjxoqluw: thiết kế supervisor đã đổi.
  - p-99951b9e: plan YAML config đang chạy.
  - p-jfa2jsuhil, p-ob4tkazsbg: luật đã nằm trong các instruction đang nạp.
- Mailbox cũ: p-s2x6ejt575, p-irt4weqipe, p-6rkfzc5n6i.
- Có từ tháng 7–10 và có thể đã mất ngữ cảnh: p-36af7086, p-782e25aa, p-b822cf9f, p-99592f2a, p-58f890f3, p-810b034e, p-73d99989 (ghi là "rủi ro mất dữ liệu", nên kiểm kỹ trước khi đóng), p-2a39f940, p-7pld4d5ka5, p-a4763bywbo, p-hbpacxb3mw.
- Dọn dẹp tổng: p-xwlnza4fsz (277 dòng chưa đối soát), p-u4gmg3dqfx (89 plan cũ không đọc được), p-ze62ygxmgw (88 nhánh), p-zhjqb4sxfk.
- Cần đo trước khi kết luận: p-mqxnwwhnf4 và p-ogziciqtrb. Hai dòng này nằm ở các nhóm 3 và 4, không phải ứng viên đóng.
