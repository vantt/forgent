# fgOS và các giải pháp của fgOPC: so sánh domain coding theo từng nhóm

Ngày 2026-12-18. Chỉ đọc, không có thay đổi mã. Sáu agent đọc song song, mỗi agent một nhóm; báo cáo này gộp kết quả của chúng.

## 0. Phạm vi và độ tin cậy

- **Bên so sánh:** fgOS (repo này) với các giải pháp mà dự án anh em `~/project/fgOPC` đã nghiên cứu và chưng cất: Multica (bản fork `~/project/multica`), Paperclip, OpenMausBot (và `openmausbot-teams`), Kaneo, gr8r-studio, cùng đội coding mà chính fgOPC đề xuất (`fgOPC/docs/research/coding-team.md`, `docs/research/agent-team-models/coding.md`).
- **Đội coding của fgOPC mới là đề xuất,** chưa chạy thật (chính tài liệu ghi các bước kỹ thuật chưa thử). Mọi điểm của nó chấm trên thiết kế.
- **Điểm số** (thang 5) là ước lượng từ cấu trúc mã và tài liệu. Chưa chạy thử giải pháp nào. Chỉ vài mục có số đo thật, đã nêu nguồn.
- **Nhãn kết luận:** GIỮ+TỐT HƠN, HỌC, BỎ, KHÔNG NHẬN (kèm nguyên tắc xung đột), KHÁC-NHAU-CHÍNH-ĐÁNG.
- Kaneo và gr8r-studio gần như không có gì thuộc các nhóm so sánh (Kaneo là kanban, gr8r là giao diện mẫu).

## 1. Bảng điểm gộp (tất định / nhanh / rõ ràng)

| Nhóm | fgOS | Multica | Paperclip | OpenMausBot | Đội coding fgOPC |
|---|---|---|---|---|---|
| Hạ tầng | 5 / 3 / 4 | 3 / 4 / 4 | 3 / 3 / 2 | 4 / 4 / 4 | không có hạ tầng riêng |
| Điều phối | 4 / 3 / 4 | 4 / 5 / 4 | 3 / 4 / 3 | 3 / 4 / 3 | 2 / 3 / 4 |
| Workflow từng flow | 4 / 3 / 4 | 3 / 4 / 3 | 2 / 3 / 3 | không so được | 2 / 4 / 4 |
| Instruction và trí tuệ | 5 / 3 / 4 | 4 / 4 / 3 | 3 / 3 / 3 | 3 / 4 / 4 | 2 / 4 / 4 |
| Bảo mật và quản trị | 4 / 3 / 3 | 3 / 5 / 3 | 4 / 3 / 4 | 3 / 4 / 4 | 2 / 4 / 3 |
| Ba thuộc tính xuyên suốt | 5 / 2 / 3 | 3 / 4 / 4 | 4 / 3 / 3 | 3 / 4 / 4 | 2 / 3 / 4 |

**Đọc bảng:** fgOS dẫn về độ tất định, chậm nhất về tốc độ. Các giải pháp khác nhanh vì ít cổng, và đánh đổi bằng việc không có cổng verify, không có merge slot, không có review tách mạch. Số đo duy nhất về tốc độ: một plan mất 3,0 đến 53,5 giờ từ `ready` đến `done` (năm plan gần nhất); chờ chủ trả lời chiếm 62% ở plan dài nhất và dưới 5% ở bốn plan còn lại (`plans/reports/measure-261210-1114-where-plan-time-goes-p-mqxnwwhnf4.md`).

## 2. So sánh theo nhóm

### 2.1 Hạ tầng

| Cơ chế | fgOS | Giải pháp khác | Kết luận |
|---|---|---|---|
| Mô hình tiến trình | CLI Rust, không daemon trung tâm; một supervisor cho mỗi attempt; watcher bằng timer hệ điều hành (`packages/run-supervisor/rust/src/gate.rs`, `packages/distribution/rust/src/timer.rs`) | Multica: daemon Go cộng Postgres (`server/internal/daemon/daemon.go`) | GIỮ+TỐT HƠN |
| Tiến trình mồ côi | Định danh bộ ba (pid, start time, boot id), gửi tín hiệu bằng `pidfd_open`, `ProcSweeper` (`packages/process/rust/src/facts.rs`, `sweep.rs`) | Multica: `Setpgid` và kill nhóm sau 5 giây; Paperclip: reaper 5 phút | GIỮ+TỐT HƠN |
| Sandbox | bwrap pid-namespace, Job Object, `macos-tree` (`containment/linux.rs`) | OpenMausBot: bwrap kèm cổng thoát mạng `egress-gate.ts` | HỌC cổng thoát mạng (chưa kiểm fgOS có chặn mạng không) |
| Worktree | Worktree mỗi phase; gỡ chỉ khi đã giao (`fgos worktree remove --delivered-to`) | Multica: dọn theo TTL (`gc.go`); Paperclip: hơn 40 file `workspace-*.ts` | GIỮ+TỐT HƠN; Paperclip là ví dụ over-built |
| Kho trạng thái | Log chỉ-thêm có fsync, niêm phong vào `refs/fgos/events/<machine>`; không có sqlite (`packages/event-store/rust`) | Paperclip embedded-postgres; OpenMausBot SQLite; gr8r một blob localStorage (last-write-wins) | GIỮ+TỐT HƠN |
| Chạy lại sau sự cố | `adopt` quyết toán attempt; chưa thấy cờ "đã tác động ra ngoài" | OpenMausBot: chỉ chạy lại khi engine từ chối trước khi nhận, không chạy lại khi đã push hay post (`server/resume-recovery.ts`, `docs/runtime-contract.md` I8) | HỌC |
| Failover hạn mức | `rotation-walk.v1.json` xoay giữa các pool | OpenMausBot cấm xoay tài khoản cùng nhà cung cấp vì điều khoản (`server/limit-failover.ts`) | KHÔNG NHẬN một phần; chưa kiểm pool có cùng nhà cung cấp không |
| Đóng gói | `install.sh` chỉ cài `fgctl`, kiểm SHA256, kích hoạt tường minh | Multica: Homebrew, tự cập nhật daemon | GIỮ+TỐT HƠN |
| Quan sát | `packages/observe`, `fgos friction/metrics` | Paperclip run-log, OpenMausBot decision-log | GIỮ+TỐT HƠN |

**BỎ:** phần Node còn sót (baseline `test/node-files-baseline.txt`); nhiều lớp spec nói cùng một hành vi containment; các adapter `cli-spawn` và `herdr-spawn` chỉ còn để từ chối.

### 2.2 Điều phối

| Cơ chế | fgOS | Giải pháp khác | Kết luận |
|---|---|---|---|
| Ai khởi động agent | Bảy persona cố định, quyền biên dịch vào crate (`head-permissions.v1.json`) | Paperclip: org chart qua `reportsTo`; Multica: daemon nhận task từ hàng đợi | KHÔNG NHẬN org chart (nguyên tắc khai báo và tất định) |
| Admission | `admission_verdict` trả mã lý do (`held-max-leads`...); trần theo bộ nhớ, đĩa (`portfolio.rs`) | Paperclip: UPDATE điều kiện trả 409; Multica: 6 task đồng thời mỗi agent | GIỮ+TỐT HƠN |
| Claim và lease | Ref tạo-một-lần trên origin; **không có hết hạn và không có takeover** (`work-state/spec.md` dòng 60; `backlog-door.v1.json` không có mã expire) | Multica: lease 45 giây, gia hạn 15 giây (`055_task_lease_and_retry.up.sql`) | HỌC: hàng watcher báo claim mồ côi, người quyết, không tự cướp |
| Gộp wake | Trùng theo id; wake chỉ báo sức chứa không đánh thức LLM (`wake.rs`) | Paperclip: `coalescedCount` | GIỮ+TỐT HƠN (**đã có**, đính chính nhận định trước) |
| Chống wake chạy vòng | `wakeFailureLimit: 3`, `maxRounds`, `mainCommits.perHourMax: 12`; chưa có dò chuỗi "cùng nguồn hai lần" | Multica: tạm dừng khi cùng một luật hai lần trong chuỗi hoặc 12 lần mỗi giờ | GIỮ+TỐT HƠN; chỉ thêm khi có bằng chứng vòng thật |
| Hộp thư | `maxPerWindow: 12`/600 giây, `chain.maxDepth: 6`; notice không đánh thức ai; số chưa đo thực tế | Paperclip: "mentions are context only" | GIỮ+TỐT HƠN |
| Xung đột song song | Footprint, `write-scope`, `resource-referee`, `land-base-overlap` | Paperclip: một assignee; Multica: chưa thấy kiểm trùng đường dẫn | GIỮ+TỐT HƠN (điểm mạnh riêng) |
| Ngân sách | Chỉ trần đĩa, bộ nhớ, lane; **không có trần token hay tiền** | Paperclip: `reserveRunBudget` chặn trước khi chạy; OpenMausBot: sentinel | HỌC, cần chủ chọn (fgOS chạy trên gói thuê bao CLI) |
| Retry mồ côi | `adopt` quyết toán, lead không retry mù | Multica: tự chạy lại tối đa 2 lần | KHÔNG NHẬN (đúng và ổn định trước) |
| Phát hiện kẹt | Từ pane thật và trạng thái giao thức; không có file heartbeat (`run-supervisor/spec.md` dòng 91); `sessionGoneLimit` và `sessionNoResultLimit` **mặc định 0 (tắt)** | Multica: heartbeat 15 giây | GIỮ+TỐT HƠN; bật hai giới hạn khi có số đo |
| Leo thang | Câu hỏi có mặc định tự áp sau 120 phút | OpenMausBot: tối đa 3 leo thang mỗi giờ | GIỮ+TỐT HƠN |

### 2.3 Workflow và logic từng flow

| Flow | fgOS (cứng hay chữ) | Giải pháp khác | Kết luận |
|---|---|---|---|
| Làm rõ yêu cầu | `discover.yaml`, `shape.yaml` có bước máy trước khi hỏi người | fgOPC Khoa SPEC, vốn chép từ skill của fgOS | GIỮ+TỐT HƠN; gắn nhãn rủi ro vào từng tiêu chí chứ không chỉ theo path |
| Phân hạng việc | `slice-kinds.yaml`: hạng suy ra từ path, cứng | fgOPC S/M/L do agent tự gắn | GIỮ+TỐT HƠN; không nhận nhãn tự khai |
| Hợp đồng plan | `plan/rules.rs`, `fast_lane.rs` (cứng) cộng `scripts/plan-contract-check.mjs` (Node) | fgOPC PLAN bằng chữ | GIỮ; **BỎ** bản Node song song |
| Reality gate | `evidence.rs` kiểm hình dạng báo cáo sáu chiều; chưa kiểm `file:line` trích dẫn có thật | Paperclip `qa-acceptance` | GIỮ+TỐT HƠN |
| Implement | Footprint, `land-outside-footprint`; **không có TDD đỏ-trước** (đã tìm trong `domains/coding/skills`) | fgOPC Minh TDD | HỌC: một dòng trong `plan-contract.md` |
| Verify | `verify.rs`: không shell, dừng ở lỗi đầu, từ chối cây dirty, bằng chứng gắn tree | fgOPC chỉ đề nghị `make check` | GIỮ+TỐT HƠN; cho land đọc bằng chứng này |
| QA không đọc mã | Không có vai riêng; có `independence-blind` cho review | fgOPC QA Vy chạy app thật | HỌC |
| Review | `review-item.md`, guard `review-cites-diff-and-verify`; **không có dò test bị xoá hay bỏ qua** | fgOPC Quân: P0 đến P3, `gate-integrity` | HỌC `gate-integrity` |
| Land | `land.rs`: merge thử, kiểm overlap, merge slot, journal | GitHub PR | GIỮ+TỐT HƠN |
| Pre-land | Phần lớn là chữ trong `domains/coding/AGENTS.md` | CI của GitHub | **BỎ**: thay bằng guard máy |
| Release | `release.rs`: kích hoạt binary đã xác minh, có rollback | fgOPC: vai release chạy checklist | GIỮ+TỐT HƠN; không nhận "agent release" |
| Retro và tri thức | `retro.yaml`, `fgos-coding-knowledge`, friction, coach | fgOPC: tối đa một bài học vào `docs/solutions/` | GIỮ+TỐT HƠN |
| Bàn giao | Suy từ milestone và bằng chứng | Multica, Kaneo: cột kanban với handler tự gán | KHÔNG NHẬN (một cửa) |

**BỎ thêm:** workflow `coding/cleanup` chỉ có một bước `operation: none` (đề xuất, chưa kiểm ai gọi).

### 2.4 Instruction, skill và trí tuệ

| Cơ chế | fgOS | Giải pháp khác | Kết luận |
|---|---|---|---|
| Kho luật | 33 unit trong `core/instructions/`, ACE kiểm trùng và xung đột | Multica: chuỗi instructions do người đặt tay | GIỮ+TỐT HƠN; thêm ngưỡng byte vào `check` |
| Trần phần luôn nạp | `AGENTS.md` **42.751 byte**; `instruction-audit` chỉ báo, không chặn | gstack: trần token chỉ giảm; Multica chặn 8000 ký tự (chỉ thấy trong tài liệu fgOPC); OpenMausBot `AGENTS.md` 1,3 KB | HỌC |
| Cái luôn nạp và cái nạp khi cần | Luật L8, skill nạp theo gọi | Paperclip `AGENTS.md` 13 KB | GIỮ cơ chế, **BỎ** độ dày |
| Persona | `core/agents/*.yaml` kèm `head-permissions.v1.json` (code ép) | fgOPC: vai bằng chữ, tự chấm tiêu chí ranh giới 1 trên 2 | GIỮ+TỐT HƠN |
| Chọn model | `bind()` và `fgos dispatch decide`; hook chặn gọi Agent không qua cửa này | Multica, Paperclip: người đặt theo từng agent | GIỮ+TỐT HƠN |
| Tách phần đổi theo lượt khỏi brief | Chưa kiểm `compose.rs` | Multica `perTurnContextBlocks` giữ prompt cache | HỌC (cần rà mã) |
| Revision instruction | Git là lịch sử | Paperclip: bảng revision và authorization | KHÔNG NHẬN (L10, RUL104) |
| File SOUL | Persona 3 dòng trong yaml | OpenMausBot-teams, fgOPC | KHÔNG NHẬN (RUL104) |
| Vòng học | friction, metrics, coach (trần 3 tín hiệu, 3 đề xuất; không sửa luật sống) | fgOPC distill; "dự đoán rồi chấm" | GIỮ; coach nên chấm lại luật cũ bằng số đo (chưa kiểm có làm không) |
| Eval skill | 5 file test cấu trúc | Paperclip `evals/promptfoo`, OpenMausBot `evals/skill-bench` | HỌC: 3 ca golden cho mỗi skill chủ chốt |
| Hội đồng | `domains/council` (`council-lite`, `delphi`...) | fgOPC khuyên tránh tranh luận đạt đồng thuận | HỌC một phần: reviewer khác nhà cung cấp với người viết (chưa đọc cấu hình hiện tại) |
| Checklist thiết kế team | Chưa có | `team-design-checklist.md` (15 tiêu chí; README của fgOPC còn ghi 14) | HỌC: dùng tự chấm khi thêm domain mới |

**BỎ:** `ready-plan-runs-unattended` (7,6 KB), `dispatch-decide-door` (4,4 KB), `capability-routing-rules` (3,4 KB) nên thành tóm tắt cộng tham chiếu; khối "Impact-analysis capability gate" có thể bị nạp hai lần (chưa chạy `instruction-audit`); 12 file prompt-template của panel kiến trúc (chưa có số liệu tần suất).

### 2.5 Bảo mật và quản trị

| Cơ chế | fgOS | Giải pháp khác | Kết luận |
|---|---|---|---|
| Cờ Iron Law | `--acknowledge-iron-law` là lời caller tự gõ; lần từ chối chỉ in stderr, không ghi | Không có giải pháp nào có cổng tự xác nhận tương tự | **BỎ**; plan nháp `261218-1217-iron-law-refusal-from-facts`, chờ `q-wb6tznw64v` |
| Merge consent | Quyết từ diff thật; hỏi 20 trên 80 commit (25%) | OpenMausBot `auto-approve.ts` | GIỮ cách quyết; **BỎ** việc hỏi khi diff nằm trong footprint đã duyệt (plan `261218-1049-merge-consent-plan-footprint`, chờ `q-jzlvzktpfh`) |
| Duyệt thường trực | Chưa có | fgOPC `coding.md` §3.3: sổ duyệt kèm nguyên văn của chủ | HỌC ý; quyền phải sinh từ footprint và class rủi ro máy kiểm được, không từ câu chữ |
| Kênh được coi là người duyệt | Chỉ hook, dashboard, CLI không có tổ tiên agent; **spec tự nhận "same-user limit"**: tiến trình cùng user vẫn giả được hook | Paperclip: bảng `approvals` | GIỮ; đừng gọi là ranh giới bảo mật, chỉ ngăn gõ nhầm |
| Heuristic chữ trong `decide.rs` | `TODO:`, `FIXME(`, `## Outstanding questions` phải là `None`, `REVERSIBLE` | Multica luôn `bypassPermissions` | **BỎ** phần chữ, thay bằng trường có cấu trúc (chưa kiểm tỷ lệ dương tính giả) |
| Confinement | bwrap, 9 probe; **`runner.confinement.strict` mặc định `false`**; đầu spec mâu thuẫn với thân spec về đã chứng nhận chưa | Multica chạy bypass, ranh giới chỉ là user hệ điều hành | GIỮ+TỐT HƠN; chuyển `strict` thành `true` theo doctor |
| Env khi spawn | Grep `packages/execution/engine/src` không thấy `env_clear` hay danh sách strip | OpenMausBot `server/credential-env.ts` | HỌC; cần một probe vì bwrap có thể đã che |
| Token theo task | Không có; quyền đến từ writer identity | Multica `mat_…` theo task; Paperclip JWT 48 giờ | HỌC phần gateway |
| Danh tính | `packages/identity`, `fgos identity mint`; "two-machine proof pending" | Paperclip `activityLog` | GIỮ+TỐT HƠN |
| Input không tin cậy | `untrusted-input.md`, mailbox không mang quyền; §17 mailbox ghi chưa ký | OpenMausBot: luật untrusted ở tầng ngoài payload | GIỮ+TỐT HƠN; thêm test cho đường mailbox |
| Component authority | `authority check` trả 0 vi phạm; mỗi `exceptions` có lý do và row | fgOPC chỉ có lint, build | GIỮ+TỐT HƠN |
| Audit | Event store, receipt, `verify-receipt` | Paperclip `activity_log` | GIỮ+TỐT HƠN |
| Secrets | `packages/secrets/rust` "partly built", chưa có verb `fgos secrets` | OpenMausBot: secret-ref dùng một lần | HỌC: nối redaction vào ghi transcript và log |
| Ngân sách cứng | Không có | Paperclip `budget_policies` | HỌC, cần chủ chọn |

### 2.6 Ba thuộc tính xuyên suốt

**A. Độ tất định.** Verify, land, release do code quyết. Plan chỉ được kiểm hình dạng; implement và review chủ yếu là chữ. Ước lượng phân loại thủ công 33 luật `core/instructions/`: 9 có cơ chế, 9 có một phần, **15 là chữ thuần** (mission-boundary, product-priority-order, rul104, rul11, agent-shell-commands, before-touching-code, documentation-door, impact-analysis-capability-gate, ba file head-first-step, capability-routing-rules, dispatch-decide-door, domain-doctrine-read, gateway-start-door). Chưa chạy `instruction-audit` để kiểm. Bằng chứng luật chữ hay thất bại: friction store chỉ có 25 record tháng 11 và 2 record tháng 12, và lệnh trong luật thiếu cờ `--subject` nên bị từ chối ngay lần đầu (`analysis-261211-1052-land-tail-measures-and-friction-gap.md`).

Cái giá của sự tất định (đã tài liệu hoá): `ref-write-failed-recovery-required` và `fgos git recover` (`docs/platform/git/spec.md` dòng 199–203); cảnh báo ledger ở 100.000 mục hoặc 64 MiB, chặn cứng ở 1.000.000 (`packages/git/rust/src/wal.rs`); mỗi candidate land nặng khoảng 5 GB kèm build; qua cổng p50 183,8 ms so với 6,8 ms khi không qua cổng (`council-261022-2148-harden-t2-seat-redteam.md`).

**B. Tốc độ.** Số đo có sẵn: năm plan gần nhất 53,5 / 21,2 / 21,9 / 11,9 / 3,0 giờ; 395 trên 395 record `fgos.question.asked` thiếu `ref:plan`, `m2-worker-time` chỉ phủ 3 trên 137 plan, nên phần thời gian còn lại không tách được. 163 câu hỏi trong 7 ngày, chủ chọn option khuyến nghị 95% số lần (`ds-jxoz3h2qgk-when-to-ask`); "193 giờ chờ" là chờ cộng dồn, chỉ là cận trên. Đuôi land 683 giây vẫn là giả thuyết đến khi có record `fgos.land.tail`. Tài liệu fgOPC không có số đo thời gian cho các giải pháp khác.

**C. Độ rõ ràng.** fgOS có 84 mã từ chối trong `head-request-refusals.v1.json` và 65 trong `head-session-refusals.v1.json`, câu hỏi 5 phần do máy ép, `reading-map.md` 252 dòng. Điểm yếu: spec rất dài (`git/spec.md` 1513 dòng, `work-state/spec.md` 1373, `event-store/spec.md` 1284; tổng 20.069 dòng spec dưới `docs/platform`). Multica và Kaneo dễ hiểu hơn nhờ cột trạng thái; OpenMausBot có `AGENTS.md` 27 dòng trỏ sang tài liệu verify.

## 3. Tổng hợp quyết định

### GIỮ và làm tốt hơn
1. Cổng verify gắn cây git và cửa land. Làm tốt hơn: ghi thời gian cả gate đỏ; cho land đọc bằng chứng verify.
2. Phát hiện xung đột trước khi chạy. Làm tốt hơn: in cặp đường dẫn va nhau ra `fgos supervisor plans`.
3. Kho sự kiện niêm phong vào git và nhận diện tiến trình theo dữ kiện. Làm tốt hơn: `doctor` đo độ trễ seal (chưa kiểm doctor đã có chưa).
4. ACE và `bind()`; vai có ranh giới do code ép.
5. Câu hỏi 5 phần do máy ép cộng mặc định tự áp.
6. Schema work-item không cho ghi stage tay.

### HỌC (theo giá trị trên chi phí)
1. `gate-integrity`: dò test bị xoá, bỏ qua, ngưỡng nới. Một check trong `verify.checks`.
2. Trần byte cho khối luôn nạp. Một test, trần chỉ giảm.
3. Danh sách env bị bỏ khi spawn, sau một probe.
4. Hàng watcher báo claim mồ côi.
5. Cờ "đã tác động ra ngoài" trong receipt của attempt.
6. QA chạy sản phẩm thật, không đọc mã.
7. "Test đỏ trước" cho từng tiêu chí.
8. Golden eval cho skill chủ chốt.
9. Cổng thoát mạng cho sandbox.
10. Ghi `ref:plan` vào mọi record câu hỏi và record chạy.

Cần chủ chọn vì là tính năng mới: trần chi phí token; luật không xoay tài khoản cùng nhà cung cấp.

### BỎ
1. Cờ `--acknowledge-iron-law` và cấu hình đi kèm.
2. Hỏi merge consent cho diff trong footprint đã duyệt.
3. Heuristic chữ trong `decide.rs`.
4. Luật chữ thuần không cơ chế (15 trong 33): nén hoặc gắn cơ chế.
5. `scripts/plan-contract-check.mjs` (đã có plan `261217-2108`).
6. Phần pre-land bằng chữ trong `domains/coding/AGENTS.md`.
7. Các unit luôn nạp quá dài; có thể khối Impact-analysis bị nạp hai lần.
8. Các đường settle chuỗi git rời nhau; adapter `cli-spawn` và `herdr-spawn` chỉ còn để từ chối; workflow `coding/cleanup`.

### KHÔNG NHẬN
Cột kanban với handler tự gán (một cửa); org chart `reportsTo` (khai báo và tất định); tự chạy lại task mồ côi (đúng và ổn định trước); bảng revision instruction cạnh git và file SOUL (RUL104); định giá tiền cho ngân sách (tất định nhị phân); coordinator tự làm việc (persona lead chỉ đọc).

## 4. Đính chính

- Lượt tổng hợp đầu tiên đề xuất mở ba row (giới hạn chuỗi wake, gộp wake, chặn admit theo khung). Dựa trên suy luận chưa grep. Agent điều phối đã grep và thấy fgOS đã có gộp wake và chống vòng wake nhiều tầng. **Không mở ba row đó** theo hướng ban đầu.
- "20 retained land candidates" là giới hạn liệt kê (20 mục gần nhất), không phải số kẹt. "24 worktree bị giữ lại" đo trực tiếp từ `fgos git status` ngày 2026-12-18, không có tài liệu nào ghi nhận.
- Số đo Iron Law hai nơi khác cửa sổ thời gian (74 trên 1300 commit non-merge từ 2026-12-08; 19 trên 204 trong báo cáo đo của plan Iron Law). Không mâu thuẫn, không nên trộn.

## 5. Điểm chưa kiểm chứng

- Chưa chạy giải pháp nào; điểm số Multica, Paperclip, Kaneo, OpenMausBot suy từ cấu trúc.
- Mâu thuẫn chưa giải giữa hai agent: review có form do máy ép (`review-item`, guard `review-cites-diff-and-verify`) nhưng nội dung phán đoán thì không; một agent kết luận "không có verb review tất định".
- Chưa đọc `land.rs` để xác nhận nó không đòi bằng chứng verify; `deliver.yaml` còn nhắc "post-merge verify" ở cửa approve, nên có thể có hai đường song song.
- Chưa kiểm: `fgos-coding-planning` có bắt đọc friction hay knowledge trước khi lập plan; máy có xác nhận `file:line` trong reality gate; coach có chấm lại luật cũ; cấu hình `runner.patterns.code-change` (provider của reviewer); `compose.rs` có tách phần đổi theo lượt; bwrap có chặn mạng và che env.
- Chưa kiểm: tick watcher có kích ngay khi trạng thái plan đổi hay chờ 60 giây; span `fgos.supervisor.wake` có ghi số wake đã gộp; Multica có kiểm trùng đường dẫn giữa task song song.
- Bước test "22 phút" chưa có phép đo nguồn.
- Chưa kiểm trước khi mở row: backlog đã có row cho các mục HỌC nào chưa.
- Chưa đọc `fgOPC/docs/comparison-*.md` và `aicoworker-architecture.md`; phần Kaneo và gr8r dựa vào bài học đã chưng cất.

## 6. Câu hỏi còn mở cho chủ

1. Mở các row cho nhóm HỌC (sau khi kiểm trùng backlog), hay chọn trước một vài mục?
2. Trần chi phí token có đáng làm khi fgOS chạy trên gói thuê bao CLI?
3. Pool tài khoản của seat binding có gồm nhiều tài khoản cùng nhà cung cấp không (nếu có, đây là rủi ro điều khoản)?
