# Tổng hợp audit: vì sao fgOS chậm, và làm gì để nhanh hơn và ổn định hơn

Ngày 2026-12-13 (giờ Asia/Saigon). Người viết: advisor tổng hợp từ năm bản audit chỉ-đọc
(`audit-1` transport, `audit-2` land/gate, `audit-3` test, `audit-4` hạ tầng, `audit-5` quy trình) cùng một số
kiểm tra tại chỗ trên repo. Không ghi state, không sửa file nào được git theo dõi.

## 0. Ba bước nên làm trước tiên

1. **Ngừng việc fgOS tự làm nghẽn máy của chính nó (làm trong tuần này, agent tự quyết được).** Cho tiến trình
   `events sync --opportunistic` chạy đúng một bản tại một thời điểm, bỏ việc quét toàn bộ ledger 126 nghìn file ở mỗi
   lần sync, và rút ngắn thời hạn lưu các biên nhận `remote-*`. Đây là nguyên nhân làm một lệnh `fgos` vốn 36 ms đến 2 s
   thành 4 đến 47 s khi máy tải nặng, và là một nguồn gây test đỏ giả.
2. **Làm cho một lần land rẻ và thử lại được (2 đến 3 tuần, phần lớn là cải thiện cơ chế đang có).** Tái dùng gate theo
   từng gate thay vì tất-cả-hoặc-không, chỉ dựng một candidate cho mỗi lần thử, chạy regenerate một lần, không biên
   dịch từ target rỗng, và từ chối sớm những lỗi biết trước (checkout chính bẩn, đĩa thấp). Land hiện thất bại khoảng
   một nửa số lần và là khối chờ lớn nhất trong mọi plan đã dựng lại.
3. **Mở làn nhanh cho thay đổi nhỏ (cần owner chọn, câu hỏi Q1).** Một head, một worktree, một unit, test bị ảnh
   hưởng, một lần review, `fgos land`. Bỏ shaper, planner, plan.md, kiểm tra hợp đồng plan, admission, phiên lead và các
   commit tiến độ. Đây là bước trả lời trực tiếp lời phàn nàn "30 phút thành 3 đến 8 giờ"; nó chỉ đạt 30 đến 45 phút khi
   bước 1 và bước 2 đã xong, còn nếu làm riêng thì đạt khoảng 1 đến 1,5 giờ.

Một câu về `fgos request result`: lệnh này không làm việc gì. Nó chỉ đọc một file ticket mỗi 200 ms trong tối đa 50 giây
rồi trả về, không in gì trong lúc chờ. Thời gian chờ của nó chính là thời gian của `land` hoặc `run` phía sau. Nó trông
như treo vì ticket không ghi tiến độ và không ai đánh thức head khi ticket xong.

## 1. Đối chiếu năm bản audit

### 1.1 Những điểm các audit xác nhận lẫn nhau

| Kết luận | Audit nêu | Kiểm tra tại chỗ |
|---|---|---|
| Land thất bại khoảng một nửa và phần chờ nằm ngoài merge slot | 1, 2, 5 | Slot chỉ giữ 10 đến 16 s; phần còn lại là dựng candidate, regenerate, gate |
| Tái dùng gate là tất-cả-hoặc-không | 2 | Đúng: `packages/supervision/rust/src/land.rs:3151-3186`, hàm `reusable` trả `None` khi bất kỳ `when` của bất kỳ gate nào khớp |
| Mỗi candidate biên dịch vào một target riêng và rỗng | 2, 3 | Đúng: `candidate_cargo_target`, `land.rs:934` |
| Head phải tự poll, không ai đánh thức | 1, 5 | Đúng: `RESULT_WAIT_MAX_S = 50` (`src/session-host/head-request.mjs:127`), skill lead dòng 66-69 ghi "nothing wakes you" và giới hạn 18 lần chờ |
| Phát hiện lead rảnh mất 75 phút | 5 | Đúng: `.fgos/config.yaml:418` `sessionIdleLimit: 5` nhân `idleIntervalSec: 900` |
| Chỉ hai plan chạy cùng lúc | 5 | Đúng: `.fgos/config.yaml:428` `maxLeads: 2` (mặc định chuẩn là 4) |
| Selector chọn khoảng 75% bộ test và release check chạy chậm hơn cả bộ đầy đủ | 2, 3 | Đúng: `.fgos/config.yaml:461` ép `--test-concurrency=6` |
| Các tiến trình sync con chồng lên nhau | 4 | Đúng, và vị trí chính xác hơn audit nêu (mục 1.3) |
| Máy quá tải | 3, 4 | Lúc kiểm tra: load trung bình 15 phút là 121 trên 24 nhân, swap đầy 7/7 GB, RAM 30 GB, 25 tiến trình agent (claude/codex) đang sống |

### 1.2 Những chỗ đếm trùng hoặc mâu thuẫn

1. **Ba tỉ lệ land thất bại không phải ba bằng chứng độc lập.** 48% (audit 1, 80 ticket), 53% (audit 2, bảng của thảo luận
   ds-aj3jnoasai), 61% (audit 5, 28 bản ghi Observe) lấy từ các mẫu chồng lên nhau. Ngoài ra chúng gộp cả những lần từ
   chối rẻ và đã được sửa: 11 lần `merge-slot-busy` thuộc thời chờ slot còn 30 giây (nay là 15 phút), `land-paths-empty`
   là lỗi người gọi. Nếu chỉ tính những lần thất bại làm mất công (gate đỏ, regenerate hỏng, checkout bẩn, hết lượt thử,
   đĩa thấp) thì tỉ lệ vào khoảng 30 đến 45%. Con số này vẫn rất cao, nhưng không nên cộng ba con số lại.
2. **Audit 1 nói 95% thời gian land là xếp hàng chờ slot; điều này chỉ đúng cho land theo `--paths`.** Land `--paths` lấy
   slot trước rồi mới làm, nên nó chờ sau một land nhánh đang chạy gate dưới slot. Với land nhánh, phần lớn thời gian
   nằm ngoài slot (dựng candidate, regenerate, gate): 234 s tổng so với 15 s giữ slot. Vì vậy sửa "hàng chờ slot" (audit 1,
   sửa số 4) kém quan trọng hơn sửa chi phí mỗi lần thử (audit 2).
3. **Audit 5 đề xuất "cho mỗi candidate một cargo target riêng (p-pxkuwxapom)", nhưng việc đó đã làm ngày 2026-12-09 và
   chính nó là nguyên nhân biên dịch nguội mà audit 2 và audit 3 nêu.** Hướng đúng là giữ sự cô lập nhưng không bắt đầu
   từ target rỗng. Lưu ý thêm: audit 2 đề xuất bản sao copy-on-write, nhưng ổ đĩa của máy này là ext4, không có reflink,
   nên cách đó không dùng được ở đây.
4. **Audit 5 viết "land gate chạy full suite" là không chính xác.** Land gate chỉ chạy 7 file cố định, test do lead nêu
   và `cargo test` của các crate bị đổi (audit 2, cấu hình `land.gates` đã đọc lại). Bộ test rộng nằm ở verify của worker
   và ở `release check --worktree`.
5. **Audit 3 viết verify mặc định của worker là `npm test`; thực tế mềm hơn.** `domains/coding/task-specs/implement-item.md:22`
   ghi "`npm test`, hoặc một lệnh hẹp hơn cho item tiny/small". Vấn đề thật là thói quen: 72 file phase ghi `npm test`,
   36 file ghi `cargo test --workspace`, không file nào ghi `test-affected`.
6. **Vòng release 1 đến 2 giờ (audit 4) và 8 giờ chờ rc của plan B (audit 5) là cùng một loại chi phí, và chỉ áp dụng
   khi fgOS sửa chính nó.** Một project khác dùng fgOS không trả chi phí này. Không cộng nó vào bức tranh chung của
   "một thay đổi nhỏ".
7. **`npm test` 461 s (audit 3) so với 1354 đến 1435 s (audit 4, 5) không mâu thuẫn.** Cùng một bộ test, một lần trên
   máy rảnh và một lần trên máy tải. Chênh lệch 3 lần này chính là số đo của tải máy.
8. **Tỉ lệ unit hỏng 53% (audit 1, 58 ticket) so với 41% (audit 5, 142 run)** là hai mẫu khác nhau. Dùng khoảng 41 đến 53%.
9. **Tổng 382 giờ chờ owner (audit 5) không cộng được vào thời gian plan.** Nhiều câu hỏi chờ song song và nhiều câu
   không chặn việc nào. Chưa đo được phần thật sự chặn vì bản ghi thiếu `ref:plan`.

### 1.3 Những chỗ kiểm tra tại chỗ cho kết quả khác audit

1. **Lưu lượng commit lên main đã giảm mạnh so với con số audit 2 dùng.** Audit 2 lấy trung bình 15 ngày là 121 commit mỗi
   ngày. Đếm lại theo ngày: 12-03 là 235, 12-04 là 249, 12-05 là 173, rồi 12-06 đến 12-09 còn 62 đến 98, 12-10 là 66,
   12-11 là 46, 12-12 là 21. Tỉ lệ commit có code tăng từ 22% lên khoảng 30%. Hệ quả: xác suất một land bị commit khác
   làm mất gate (64 đến 79% theo audit 2) hiện thấp hơn nhiều, có thể vào khoảng 20 đến 40%. Chưa rõ lưu lượng giảm vì
   quy tắc writes-to-main có hiệu lực hay vì ít plan chạy hơn (12-12 là thứ Bảy). Bằng chứng phù hợp: sáu lần land thất
   bại từ 12-11 trong Observe đều là lỗi môi trường hoặc lỗi tất định (`land-regenerate-failed`, `land-gate-failed`,
   `main-checkout-dirty-overlap`, `capacity-held`), không lần nào là thua đua. Vì vậy tái dùng theo từng gate vẫn đúng
   nhưng lợi ích hôm nay nhỏ hơn audit 2 ước tính; chi phí nguội của mỗi lần thử và lỗi môi trường mới là phần lớn.
2. **Cơ chế chồng sync con: audit 4 đúng về hiện tượng, vị trí trong code khác một chút.** `sync_with_fs` nhận sổ ngay sau
   khi lấy khóa seal (`packages/event-store/rust/src/sync.rs:262-290`), và lấy khóa theo kiểu thử-rồi-thôi. Nhưng trước
   khi tới đó, `open()` của lệnh `events sync` đã gọi `diagnostics::facts`
   (`apps/fgos/src/wiring/events.rs:263-277`), và hàm này gọi `fetch_mapping_provenance`, tức quét toàn bộ ledger
   (`packages/event-store/rust/src/diagnostics.rs:27`). Mỗi tiến trình con vì thế đọc 506 MB trước rồi mới biết khóa
   đang bận. Thêm nữa, chu kỳ sync của project này là 60 giây (`.fgos/config.yaml:321`, mặc định 300) trong khi một lần
   sync dưới tải dài hơn 60 giây, nên cửa sổ đã nhận hết hạn và lệnh kế tiếp lại sinh thêm một con. Lúc kiểm tra còn 2
   tiến trình sync đang sống.
3. **Chưa kiểm chứng được:** khoảng lặng 23 giờ của plan C không có bản ghi nào giải thích. Nó có thể là máy tắt, hết hạn
   mức model, hoặc không có phiên nào sống. Không quy nó cho nguyên nhân nào.

## 2. Bức tranh nhân quả

### 2.1 Năm nguyên nhân gốc

**G1. Cửa land và cửa run thất bại muộn, khởi động nguội, và vứt bỏ việc đã xong.**
Mỗi lần thử land dựng 1 đến 3 checkout 14 876 file, chạy regenerate hai lần, biên dịch `cargo test` từ target rỗng
(1 phút 43 giây đến 4 phút 29 giây), rồi mới biết kết quả. Khi main đổi bất kỳ đường dẫn nào mà một gate rẻ quan tâm
thì mọi gate đắt chạy lại. Lỗi môi trường (`wal-record-too-large`, `git-output-limit`, `capacity-held`,
checkout chính bẩn) chỉ lộ ra sau nhiều phút và biến thành park nhiều giờ: plan D mất 16 giờ và 19 giờ, plan B mất
2,7 giờ. Phía run cũng vậy: 14 run hỏng vì hạ tầng tiêu 242 phút, nhiều hơn tổng thời gian của mọi run thành công
(139 phút); 4 run bị loại sau khi worker đã đạt vì bước commit hỏng.

**G2. Một quy trình cỡ lớn áp cho mọi việc, và các khâu nối với nhau bằng poll.**
Một thay đổi 8 dòng vẫn đi qua 14 đến 16 lần chuyển tay, 6 đến 8 phiên agent, plan 126 dòng, và 6 commit lên main.
Mỗi lần chuyển tay chờ một nhịp poll: thư ký 15 phút, phát hiện lead rảnh 75 phút, lead poll ticket 50 giây một lần
tối đa 18 lần rồi park. Supervisor là một lần thức không trạng thái, đọc lại cả danh mục mỗi lần. `maxLeads: 2` cộng
với thứ tự ưu tiên tạo hàng chờ admission (p75 là 9,5 giờ, có ca 86 giờ và 220 giờ).

**G3. Máy bị đăng ký vượt sức, và fgOS tự góp phần vào tải đó.**
Máy có 24 nhân và 30 GB RAM, swap đầy. Một lần `npm test` dùng khoảng 12 nhân trong 8 phút và một gate từng chạm
12 GB. 25 tiến trình agent cùng sống. Trên đó fgOS còn tự thêm: 14 đến 18 tiến trình sync mỗi cái đọc 506 MB; ledger
tăng 5 000 file mỗi ngày và bị quét toàn bộ ở mỗi lần fetch hay push; target cargo nguội cho từng candidate và từng
worktree (từng đầy đĩa 100%). Tải nhân mọi con số khác lên 2 đến 5 lần và sinh test đỏ giả: 61 trong 62 test hỏng ngày
12-11 đều qua khi chạy riêng.

**G4. Bằng chứng (test) quá rộng, lặp lại nhiều lần, và không có tín hiệu "main xanh" dùng chung.**
Worker chạy `npm test` ở mỗi lần return (224 đến 386 giây, hoặc 17 đến 35 phút khi máy tải). `release check --worktree`
chạy Node rồi Rust rồi authority nối tiếp nhau, khoảng 40 phút, sau một hàng chờ toàn máy. Selector chọn 75% bộ test
kể cả khi chỉ đổi một file test Rust. `cargo test --workspace` chạy 473 binary lần lượt trong 26 phút sau 8 phút biên
dịch. CI đỏ 54 trên 60 lần gần nhất và `cargo test` không bao giờ chạy trên CI, nên mỗi agent tự chứng minh lại ở máy
này, tức thêm tải cho G3.

**G5. Việc dừng lại chờ người và chờ release trong khi vẫn còn phần tiến được.**
Khoảng 14 câu hỏi owner mỗi ngày, trung vị chờ 2,6 giờ, p90 là 12,5 giờ; lead park phase trên câu hỏi. Plan B chờ rc
và live proof 8 giờ rồi đóng thành nợ. D-ADR0086 đã sửa quy tắc cho live proof; thực hành chưa theo kịp. Phần này phụ
thuộc owner nhiều nhất nên cũng khó cắt nhất chỉ bằng kỹ thuật.

### 2.2 Các vòng tự khuếch đại

- **Vòng A (land):** commit không phải code lên main, dẫn tới gate đã qua bị bỏ, dẫn tới chạy lại từ nguội, dẫn tới land
  dài hơn, dẫn tới thua đua nhiều hơn, dẫn tới lần thử thứ tư chạy gate dưới slot, dẫn tới mọi land `--paths` xếp hàng,
  dẫn tới lead hết 18 lần chờ và park, dẫn tới thêm commit park và lift lên main. Vòng này đang yếu đi vì lưu lượng
  main đã giảm, nhưng sẽ mạnh lại ngay khi số plan chạy song song tăng.
- **Vòng B (tải và đỏ giả):** máy tải, dẫn tới test timeout và đỏ giả, dẫn tới chạy lại gate 35 đến 40 phút dùng 12
  nhân, dẫn tới máy tải hơn. Target nguội cho từng candidate thêm biên dịch và đĩa, dẫn tới `capacity-held`, dẫn tới
  land bị từ chối và thử lại.
- **Vòng C (sync):** mỗi lệnh `fgos` sinh một sync con, dẫn tới bão đọc đĩa, dẫn tới mọi lệnh chậm hơn, dẫn tới lượt
  của agent dài hơn và nhiều phiên sống cùng lúc hơn, dẫn tới nhiều lệnh hơn. Mỗi lần sync lại ghi thêm biên nhận vào
  ledger nên lần quét sau dài hơn: chi phí tăng theo bình phương thời gian.
- **Vòng D (việc dở dang):** mỗi việc chờ lâu, dẫn tới nhiều việc mở cùng lúc, dẫn tới nhiều tải và nhiều lưu lượng
  main, dẫn tới mỗi việc chờ lâu hơn. `maxLeads: 2` là cái phanh giữ cho vòng này không sụp, và cái giá của phanh là
  hàng chờ admission 9,5 đến 86 giờ.
- **Vòng E (sửa chậm cũng chậm):** chính các plan làm fgOS nhanh hơn phải đi qua đường chậm này và cần một release mới
  dùng được. Plan ổn định hóa C mất 55 giờ.
- **Vòng F (mất niềm tin):** CI đỏ, dẫn tới không ai tin main xanh, dẫn tới mọi agent chạy lại bộ đầy đủ tại máy, dẫn
  tới thêm tải, dẫn tới thêm đỏ giả.

### 2.3 Ước lượng số giờ mỗi nguyên nhân gốc chiếm

Độ tin cậy thấp đến vừa: chỉ có 4 dòng thời gian được dựng lại, thời gian theo plan chưa được đo (124/124 bản ghi
`phase-time` thiếu `ref:plan`), và các nguyên nhân chồng lên nhau (G3 làm G1 và G4 dài ra). Sai số nên hiểu là cộng trừ
50%.

| Nguyên nhân | Thay đổi nhỏ (tổng 3 đến 8 giờ; mẫu là plan A, 4,4 giờ) | Plan nhiều phase (trung vị draft đến done 17 giờ; plan B 16 giờ, plan C 55 giờ) |
|---|---|---|
| Việc thật (unit, sửa, một lần review) | 0,3 đến 0,6 giờ | 2 đến 4 giờ (đo được 2 đến 26% của khoảng thời gian) |
| G2 quy trình và chuyển tay bằng poll | 1,5 đến 3 giờ, khoảng 40% | 2 đến 10 giờ, khoảng 20 đến 30% (đuôi dài do admission) |
| G1 land và run thất bại muộn | 0,5 đến 2,5 giờ, khoảng 30% | 3 đến 8 giờ, khoảng 25 đến 35% (đuôi 16 đến 35 giờ) |
| G4 bằng chứng rộng và lặp | 0,3 đến 1 giờ, khoảng 10 đến 15% | 2 đến 4 giờ, khoảng 10 đến 15% |
| G3 tải máy (phần riêng, ngoài phần đã làm G1 và G4 dài ra) | 0,3 đến 1 giờ, khoảng 10% | 1 đến 4 giờ, khoảng 10% |
| G5 chờ owner và chờ release | thường 0 đến 1 giờ, khoảng 5%, đuôi nặng | 2 đến 8 giờ, khoảng 15 đến 25% |

Đọc bảng này như sau. Với thay đổi nhỏ, quy trình (G2) là phần lớn nhất, sau đó là land (G1). Với plan nhiều phase,
land (G1) và hàng chờ (G2) ngang nhau, rồi tới chờ người (G5). G3 không phải phần lớn nhất tính theo giờ riêng nhưng nó
là số nhân của G1 và G4 và là nguồn bất ổn, nên nó đứng đầu danh sách việc cần làm.

## 3. Các phương án đã cân nhắc

### 3.1 Những ý được giữ lại (chi tiết ở lộ trình mục 4)

Sync một bản và bỏ quét ledger; hằng số chờ của `request result` và dòng tiến độ; ngưỡng watcher; verify bằng
`test-affected`; selector chính xác hơn; tái dùng theo từng gate; một candidate, regenerate một lần, target không
nguội; từ chối sớm; giữ kết quả worker khi commit hỏng; tiến độ không lên main; đánh thức khi ticket xong; làn nhanh;
giới hạn việc nặng chạy song song.

### 3.2 Những ý táo bạo hơn mà các audit chưa xét

1. **Đường thẳng "một agent, một worktree, test bị ảnh hưởng, land" có cho phần lớn giá trị không?** Có, với thay đổi
   nhỏ. An toàn thật của một thay đổi nhỏ đến từ bốn thứ: worktree cô lập, land gate trên diff, một lần review, và
   merge slot. Plan, footprint, kiểm tra hợp đồng, admission, bảng phase và bước đóng của supervisor không thêm an toàn
   cho cỡ việc này. Giới hạn: đường thẳng vẫn đi qua cửa land, nên nếu G1 và G3 chưa sửa thì nó chỉ đạt 1 đến 1,5 giờ.
   Để đúng L10, đừng xây một đường ống thứ hai cạnh đường plan: hãy cho chính cửa lead nhận một dòng backlog như một
   plan một phase với giá trị mặc định, tức là cỡ nhỏ nhất của cùng một cửa.
2. **Máy có đơn giản là quá tải không?** Có. 30 GB RAM và swap đầy cho 25 tiến trình agent cộng cargo và một bộ test
   12 nhân là không đủ. Có hai hướng không loại trừ nhau. Hướng thứ nhất là giới hạn: tại một thời điểm chỉ một việc
   nặng (bộ test đầy đủ, `cargo test`, gate của land, release check) qua hàng chờ `full-suite` đang có, thay vì thêm
   cơ chế mới. Hướng thứ hai là thêm phần cứng: nâng RAM lên 64 GB trở lên hoặc tách một máy riêng cho gate. Tiền phần
   cứng rẻ hơn rất nhiều so với hàng chục giờ chờ mỗi tuần. Trong lúc máy còn thế này, không nên nâng `maxLeads`.
3. **Nghi thức nào xóa hẳn được?**
   - Commit gán host cho plan (plan A có hai commit, cái sau sửa cái trước): chuyển vào event store.
   - Commit park, lift, park lại của cùng một phase: plan D có 93 commit trên thư mục plan. Tiến độ là log (L1), không
     phải state; đưa nó vào event store và land thư mục plan một lần lúc đóng.
   - Park vì "overlap" mà chính skill gọi là lời khuyên (plan A mất 2 giờ 12 phút).
   - Chờ rc và live proof bên trong plan: D-ADR0086 đã cấm; sửa skill và thói quen cho khớp.
   - Widen footprint qua ticket sau khi unit đã bị chặn: với đường dẫn nằm trong thư mục mà plan đã khai, cho unit tự
     mở rộng và báo cáo sau. Việc này chạm ranh giới tin cậy nên là lựa chọn của owner.
   - Vòng review không giới hạn: phase 9 của plan D có 5 vòng. Đặt trần 2 vòng, phần còn lại ghi thành nợ có tên.
4. **Daemon dài hạn cho mỗi project?** Chưa nên. Sàn của nền tảng vốn tốt (host 20 ms, lệnh Rust thuần 36 ms). Cái chậm
   đến từ bốn lỗi cụ thể đã nêu. Daemon là một thành phần mới, lớn, cần owner chọn, và nó che lỗi thay vì sửa lỗi. Xét
   lại sau khi mục A1 và A2 xong và đã đo lại.
5. **Bỏ tự-host trên chính máy làm việc?** Chi phí release (40 phút kiểm tra, một ghế gate cho cả máy) chỉ phục vụ
   mission #3. Có thể giảm tần suất: gom các thay đổi của fgOS vào một release mỗi ngày thay vì theo từng plan. Ý này
   để ở nhóm C, mức ưu tiên thấp.

### 3.3 Những ý bị loại, kèm lý do

- **Cache kết quả gate theo tree hash (audit 2, sửa số 4):** là cơ chế mới; tái dùng theo từng gate đã lấy phần lớn lợi
  ích với ít code hơn.
- **Bản sao copy-on-write của target (audit 2, sửa số 2):** ext4 không hỗ trợ reflink.
- **Băm release một lần và cắt phần mở đầu git (audit 4, F3 và F4):** tiết kiệm 100 đến 200 ms mỗi lệnh; đúng nhưng nhỏ
  so với các mục khác. Để sau.
- **Nâng `maxLeads` ngay:** làm tăng tải và lưu lượng main trước khi land rẻ đi, tức là đẩy vòng D mạnh lên.

## 4. Lộ trình xếp hạng

Cột "Loại": **ĐG** là đơn giản hóa hoặc cải thiện cơ chế đang có, agent tự quyết được theo RUL104; **MỚI** là cơ chế
hoặc hành vi mới, owner phải chọn. Lợi ích là ước lượng, cần đo lại sau khi làm.

### Nhóm A: cầm máu trong tuần này

| # | Vấn đề và bằng chứng | Thay đổi | Lợi ích dự kiến | Chi phí | Rủi ro | Loại |
|---|---|---|---|---|---|---|
| A1 | 14 đến 18 sync con, mỗi con đọc 506 MB rồi mới thấy khóa bận; lệnh nguội 4 đến 47 s | Lấy khóa thử-rồi-thôi và nhận cửa sổ ngay đầu tiến trình con, trước `open()`/`diagnostics::facts`; đưa `eventStore` `intervalSec` của project từ 60 về 300 | Lệnh nguội về gần mức ấm (36 ms đến 2 s); bớt đỏ giả do đĩa | 0,5 đến 1 ngày, hai file | Thấp; publish sự kiện chậm hơn tối đa 5 phút | ĐG |
| A2 | Ledger 126 nghìn file, tăng 5 000 mỗi ngày, bị quét toàn bộ ở mỗi fetch và push | `fetch_mapping_provenance` chỉ đọc phần chưa nén (`retained()`); lưu biên nhận `remote-*` vài giờ thay vì 30 ngày, rồi chạy `fgos git compact` | Mỗi lần sync từ hàng chục giây xuống dưới 1 giây; `doctor` hết treo | 1 đến 2 ngày | Vừa: thay đổi thời hạn lưu là bước khó đảo, cần giữ archive | ĐG (thời hạn lưu: báo owner, câu Q5) |
| A3 | `request result` im lặng, 5 đến 40 lượt poll mỗi ticket | Nâng trần chờ 50 lên 110 giây (kèm 60 lên 120 và 70 lên 130 ở hai tầng trên); in một dòng stderr mỗi 10 giây; ghi `unitRunId` và pha của land vào ticket khi đang chạy; kiểm tra runner chết ngay trong vòng chờ | Số lượt poll giảm một nửa; hết cảm giác treo; lead quyết sớm được | 1 ngày | Thấp | ĐG |
| A4 | Lead kết thúc lượt sớm thì 75 phút sau mới có người biết | `sessionIdleLimit` 5 xuống 2 và xét giảm `idleIntervalSec` cho head có plan đang chạy | Tiết kiệm 30 đến 60 phút mỗi lần lead rơi | Vài phút, chỉ cấu hình | Thấp: thêm vài lần thức supervisor | ĐG |
| A5 | Worker và phase chạy `npm test` và `cargo test --workspace`; selector chọn 377 file cho một file test Rust | Mẫu phase và task spec dùng `test-affected run`; selector không tính lượt đọc của harness (`gitAddonSourceDigest`) và không coi `tests/` là đổi artifact; đặt lại `--test-concurrency` của release check theo bộ nhớ đo được | Verify mỗi phase từ 20 đến 70 phút xuống 5 đến 15 phút; release check Node từ 39 phút xuống khoảng 10 phút | 2 đến 3 ngày | Vừa: recall của selector mới có một lần kiểm (n=1); giữ bộ đầy đủ ở release | ĐG |
| A6 | Land chỉ báo checkout bẩn, đĩa thấp, format sai sau nhiều phút; 4 run bị bỏ sau khi worker đã đạt | Kiểm tra các điều kiện này trước khi dựng candidate; khi commit hỏng thì giữ kết quả worker và cho thử lại riêng bước commit | Bỏ các lần land hỏng 6 đến 35 phút; lấy lại khoảng 67 phút trên mỗi 58 run | 2 ngày | Thấp | ĐG |
| A7 | Không đo được gì theo plan | Gắn `ref:plan` vào bản ghi run, phase, câu hỏi; ghi thời gian từng bước của land (candidate, regenerate, từng gate) | Không tiết kiệm trực tiếp; là điều kiện để biết A và B có tác dụng | 1 ngày | Thấp | ĐG |
| A8 | CI đỏ 54/60, `cargo test` không chạy trên CI | Sửa 2 lỗi clippy để job cargo chạy lại | Bước đầu để có tín hiệu main xanh dùng chung | 0,5 ngày | Thấp | ĐG |

### Nhóm B: cấu trúc, 2 đến 3 tuần tới

| # | Vấn đề và bằng chứng | Thay đổi | Lợi ích dự kiến | Chi phí | Rủi ro | Loại |
|---|---|---|---|---|---|---|
| B1 | Một commit backlog trên main làm `cargo test` của land khác chạy lại (`land.rs:3151-3186`) | Trong `reusable`, chỉ chạy lại gate có `when` khớp đường dẫn đã đổi | Một lần thua đua tốn vài giây thay vì 5 đến 20 phút; gần hết `land-retries-exhausted` và gate dưới slot. Lợi ích hôm nay vừa phải vì lưu lượng main thấp, lớn khi chạy song song nhiều | 2 đến 4 ngày kể cả test sở hữu | Vừa: phải chứng minh một gate không phụ thuộc đường dẫn ngoài `when` của nó | ĐG |
| B2 | Mỗi lần thử: tới 3 candidate, regenerate 2 lần, target rỗng (1,7 đến 4,5 phút biên dịch) | Chạy regenerate trong nhánh trước khi land, land chỉ kiểm tra `--check`; dựng một candidate; dùng lại một nhóm nhỏ target cố định thay vì target mới theo tên candidate | Mỗi lần thử bớt 3 đến 6 phút; hết `land-regenerate-failed`, `wal-record-too-large` do land ghi file sinh | 1 tuần | Vừa: cần đo lại vấn đề mtime đã dẫn tới quyết định 12-09; ghế bị giam chưa chạy được chuỗi regenerate (liên quan Q4) | ĐG, phần quyền của ghế là MỚI |
| B3 | Head giữ lượt để poll; ticket dài hơn 15 phút thành park rồi một vòng supervisor | Khi ticket xong, gửi một thư vào mailbox của head sở hữu (mailbox đã có); xóa quy tắc "never end your turn" và trần 18 lần chờ | Bớt 5 đến 17 lượt mỗi run; bớt 1 đến 3 giờ mỗi plan nhiều phase | 3 đến 5 ngày | Vừa: thư lạc thì head ngủ mãi; giữ watcher làm lưới đỡ | MỚI (Q3) |
| B4 | 88% commit lên main không phải code; plan D có 93 commit trên thư mục plan | Tiến độ phase, park, lift, gán host ghi vào event store; thư mục plan land một lần lúc đóng; thư ký gom dòng backlog theo mốc | Main còn khoảng 30% lưu lượng; ít chờ slot; vòng A yếu hẳn | 1 tuần, chủ yếu sửa skill và bảng render | Vừa: người đọc bảng phase trên main thấy chậm hơn; cần lệnh đọc từ event store | ĐG (đúng L1 và quy tắc writes-to-main) |
| B5 | Run hỏng hạ tầng chỉ lộ ở cuối (14 run, 242 phút); mã lỗi `exit-11` không nói gì | Phát hiện worker chết bằng nhịp tim trong lúc chạy; ghi lý do và đuôi stderr vào ticket | Lấy lại tới một nửa thời gian run hỏng; lead chẩn đoán trong một lượt | 3 đến 5 ngày | Thấp | ĐG |
| B6 | 360 binary test Rust chạy lần lượt, 26 phút; `land.rs` riêng 651 giây | Gộp integration test của mỗi crate thành một binary; chia nhỏ `land.rs`; chạy `cargo test -p` các crate song song trong runner đang có | `cargo test --workspace` từ 34 phút xuống 12 đến 15 phút; đĩa nhẹ hơn nhiều | 1 đến 2 tuần | Vừa: di chuyển test, không được làm yếu bằng chứng | ĐG (nextest là công cụ mới: MỚI) |
| B7 | Đỏ giả dưới tải: `closing-block` hỏng 2/5, `gateway_control` "Text file busy", `head_request` cần phiên sống | Sửa từng test; áp chính sách chạy lại một lần (đã có trong selector) cho `npm test` | Bớt các lần chạy lại gate 35 phút (tới 6 lần một đêm) | 1 tuần | Thấp | ĐG |

### Nhóm C: cần owner quyết định

| # | Lựa chọn | Lợi ích dự kiến | Chi phí và rủi ro | Câu hỏi |
|---|---|---|---|---|
| C1 | Làn nhanh cho thay đổi nhỏ qua chính cửa lead | Thay đổi nhỏ từ 3 đến 8 giờ xuống 30 đến 45 phút (sau A và B1, B2) | 1 tuần; rủi ro là việc lớn lọt vào làn nhỏ, chặn bằng điều kiện vào làn | Q1 |
| C2 | Giới hạn việc nặng song song, và hoặc thêm phần cứng | Bớt đỏ giả; mọi con số thời gian giảm 2 đến 3 lần khi máy không còn swap | Giới hạn: vài ngày, thông lượng đỉnh thấp hơn. Phần cứng: tiền | Q2 |
| C3 | Đánh thức khi ticket xong (B3) và áp mặc định của câu hỏi khi hết hạn | 1 đến 3 giờ mỗi plan; cắt phần lớn chờ owner (trung vị 2,6 giờ mỗi câu) | Rủi ro: việc đi tiếp theo mặc định rồi owner đổi ý, phải làm lại | Q3 |
| C4 | Nới ghế bị giam để chạy chuỗi regenerate; tự widen trong thư mục plan đã khai | Bớt một vòng unit cho mỗi lần thiếu đường dẫn; hết sửa tay file sinh | Chạm ranh giới tin cậy | Q4 |
| C5 | Nâng `maxLeads` và bỏ giữ thứ tự cho plan có footprint rời nhau | Cắt hàng chờ admission (p75 9,5 giờ) | Chỉ làm sau khi A, B1, B2 và C2 xong, nếu không sẽ tăng tải | hoãn |
| C6 | Daemon cho mỗi project; chuyển 55 route còn lại khỏi Node | Mỗi lệnh còn vài ms | Thành phần mới, lớn; chưa cần | hoãn |

### Thứ tự và kỳ vọng tổng

Làm A1, A2, A3, A4 trước (2 đến 4 ngày): máy bớt nghẽn và hệ thống hết "im lặng". Tiếp theo A5, A6, B1, B2: mỗi lần
land và mỗi lần verify rẻ đi. Sau đó C1 nếu owner chọn. Kỳ vọng, với sai số lớn: thay đổi nhỏ từ 3 đến 8 giờ xuống
khoảng 1 đến 1,5 giờ sau nhóm A cộng B1 và B2, và 30 đến 45 phút khi có làn nhanh; plan nhiều phase mất khoảng một nửa
thời gian không-phải-việc (trung vị 17 giờ xuống 7 đến 9 giờ), phần còn lại chủ yếu là chờ owner và admission. Tỉ lệ
land thất bại kỳ vọng từ khoảng 50% xuống dưới 20%; tỉ lệ run hỏng từ 41 đến 53% xuống khoảng 25%. Các con số này phải
được đo lại bằng A7.

Ghi chú về sứ mệnh: A1, A2, A3, B1, B2, B3, B5 và C1 đổi các cơ chế mà project khác dùng fgOS cũng nhận được
(mission #1 và #2). B6, B7, A8 và phần release chủ yếu phục vụ việc fgOS tự phát triển (mission #3) và xếp sau khi phải
chọn.

## 5. Câu hỏi quyết định cho owner

### Q1. Có mở làn nhanh cho thay đổi nhỏ không?

- **Đang xảy ra:** một thay đổi 8 dòng (plan 261209-1124) mất 4 giờ 24 phút, trong đó việc thật khoảng 35 phút.
- **Nguyên nhân:** mọi thay đổi đi cùng một đường ống 14 đến 16 lần chuyển tay, bất kể cỡ.
- **Phương án:**
  - **A (khuyến nghị, mặc định):** cửa lead nhận thẳng một dòng backlog như plan một phase, không có phiên planner,
    không plan.md, không admission riêng; điều kiện vào làn là một phase, không contract mới, không ranh giới tin cậy
    mới, không bước không đảo được. Chi phí khoảng 1 tuần; rủi ro là việc lớn lọt vào làn nhỏ.
  - **B:** giữ đường ống, chỉ rút gọn mẫu plan cho cỡ tiny. Chi phí vài ngày; chỉ bớt khoảng 30 phút mỗi việc.
  - **C:** không đổi. Không tốn gì; thay đổi nhỏ vẫn mất 1 đến 1,5 giờ ngay cả sau khi sửa land.
- **Khuyến nghị:** A.
- **Phạm vi câu trả lời:** chỉ đường đi của việc cỡ nhỏ trong domain coding; plan nhiều phase không đổi.

### Q2. Xử lý việc máy quá tải thế nào?

- **Đang xảy ra:** load trung bình 36 đến 233 trên 24 nhân, swap đầy, test đỏ giả (61/62 qua khi chạy riêng).
- **Nguyên nhân:** 30 GB RAM cho khoảng 25 tiến trình agent, cargo và bộ test 12 nhân chạy chồng nhau, không có giới
  hạn chung cho việc nặng.
- **Phương án:**
  - **A (khuyến nghị, mặc định):** mở rộng hàng chờ `full-suite` đang có để mọi việc nặng (bộ test, `cargo test`, gate
    của land, release check) chạy lần lượt; đồng thời nâng RAM hoặc thêm một máy cho gate. Chi phí vài ngày cộng tiền
    phần cứng.
  - **B:** chỉ giới hạn, không thêm phần cứng. Không tốn tiền; thông lượng đỉnh thấp hơn, hàng chờ gate dài hơn.
  - **C:** chỉ thêm phần cứng. Nhanh; không sửa nguyên nhân, tải sẽ đầy lại khi thêm plan.
- **Khuyến nghị:** A.
- **Phạm vi câu trả lời:** máy này và cấu hình song song của project; không đổi luật nền.

### Q3. Có cho ticket tự đánh thức head, và cho câu hỏi tự áp mặc định khi hết hạn không?

- **Đang xảy ra:** lead poll `request result --wait 50` tới 18 lần rồi park; câu hỏi owner chờ trung vị 2,6 giờ và phase
  đứng yên trong lúc đó.
- **Nguyên nhân:** không có gì báo cho head khi ticket xong; một câu hỏi treo giữ cả phase dù câu hỏi đã có mặc định.
- **Phương án:**
  - **A (khuyến nghị, mặc định):** làm cả hai: ticket xong thì gửi thư vào mailbox của head; câu hỏi quá hạn thì việc đi
    tiếp theo mặc định đã nêu, ghi rõ là tạm thời, trừ các câu "beyond the rule". Chi phí khoảng 1 tuần; rủi ro là làm
    lại khi owner trả lời khác mặc định.
  - **B:** chỉ đánh thức theo ticket. Chi phí 3 đến 5 ngày; không giảm thời gian chờ owner.
  - **C:** không đổi, chỉ nâng trần chờ lên 110 giây (A3). Gần như không tốn; vẫn poll.
- **Khuyến nghị:** A.
- **Phạm vi câu trả lời:** cách head chờ ticket và cách phase xử lý câu hỏi có mặc định; câu hỏi về ranh giới tin cậy
  và bước không đảo được vẫn chờ owner.

### Q4. Có nới ghế bị giam để unit tự chạy chuỗi regenerate và tự widen trong thư mục plan đã khai không?

- **Đang xảy ra:** unit sửa tay file sinh vì `npm run build:skills` và `fgos authority render` bị từ chối; unit bị chặn
  rồi lead mới xin widen qua ticket.
- **Nguyên nhân:** quyền của ghế hẹp hơn việc mà land yêu cầu nhánh phải làm.
- **Phương án:**
  - **A (khuyến nghị, mặc định):** cho ghế chạy đúng chuỗi lệnh `land.regenerate.run`, và tự widen với đường dẫn nằm
    dưới thư mục mà plan đã khai, có báo cáo sau. Chi phí vài ngày; đây là nới ranh giới tin cậy có giới hạn.
  - **B:** chỉ cho chạy chuỗi regenerate. Ít rủi ro hơn; vẫn còn vòng widen.
  - **C:** không đổi. Land tiếp tục là nơi regenerate, B2 chỉ làm được một nửa.
- **Khuyến nghị:** A.
- **Phạm vi câu trả lời:** bảng quyền của ghế worker trong domain coding.

### Q5. Có cho dọn ledger git và các sync con đang chạy ngay bây giờ không?

- **Đang xảy ra:** ledger có 126 nghìn file (506 MB), các tiến trình `events sync` chồng lên nhau và làm nghẽn đĩa.
- **Nguyên nhân:** biên nhận `remote-*` được giữ 30 ngày và bị quét toàn bộ ở mỗi lần sync.
- **Phương án:**
  - **A (khuyến nghị, mặc định):** dừng các sync con thừa, rút thời hạn lưu biên nhận `remote-*` xuống vài giờ (vẫn
    chuyển vào archive, không xóa), chạy `fgos git compact`. Chi phí dưới một giờ thao tác sau khi A2 có code; đường lui
    là archive.
  - **B:** chỉ dừng sync con và đặt chu kỳ về 300 giây, chờ A2 rồi mới đổi thời hạn lưu. An toàn hơn; máy vẫn chậm thêm
    vài ngày.
  - **C:** không làm gì cho tới khi A1 và A2 land. Không rủi ro thao tác; tiếp tục trả giá mỗi ngày.
- **Khuyến nghị:** A.
- **Phạm vi câu trả lời:** thao tác một lần trên máy này và thời hạn lưu biên nhận; không đổi định dạng WAL.

## 6. Những điều chưa biết

- Chưa có thời gian từng bước của land ngoài slot (candidate, regenerate, từng gate); chi phí dựng candidate chưa đo.
- Chưa rõ lưu lượng main giảm từ 12-06 là do quy tắc hay do ít plan chạy.
- Chưa rõ nguyên nhân khoảng lặng 23 giờ của plan C.
- Chưa có số liệu tỉ lệ dòng backlog thuộc cỡ nhỏ; audit 5 nói "phần lớn" nhưng không đếm.
- Recall của selector mới được kiểm một lần.
- Chưa đo lại vấn đề mtime khiến target của candidate bị tách riêng ngày 12-09, nên lợi ích của B2 phần target là giả định.
