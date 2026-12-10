---
id: ds-gp3bqjquhs
title: "Search space là khái niệm chung cho mọi tìm kiếm dựa trên pkm (hướng C của owner)"
status: paused
source:
  - p-peokivdmox
created: 2026-12-10
---

discussion: paused

```txt
HAND-OFF (planner)  -- chưa settled; vòng 9: Q1-Q6, Q8 đã trả lời; còn Q7
discussion: paused
source: owner 2026-12-10 (hướng C); p-peokivdmox giữ nguyên, không mở rộng (RUL104)
outcome: component T0-native `semantic-search` là crate DUY NHẤT link pkm; nó tự giữ cấu hình khai báo space của mình (không ở component-authority); mỗi search space khai báo một lần (id, component chủ, mục đích, corpus, ngưỡng đo riêng, kiểu worker, cách giữ index tươi); đường dẫn index suy ra từ SpaceId, người gọi không truyền đường dẫn; chỉ model embedding dùng chung; truy vấn nhận một SpaceId.
constraints: nguyên tắc 2 (authority T1 không phụ thuộc documentation T8); crate chung kéo pkm + ONNX tĩnh nên cần cargo feature gate chặt (test binary pkm 114-214 MB); pin pkm đổi một lần cho cả hai crate; C gom code, không gom dữ liệu (mỗi space vẫn một db); recall gate của doc locate không được hồi quy; RUL104 (tốt hơn, không to hơn); L10 (chuyển hết consumer, xoá đường cũ cùng đợt).
non-goals: hàm truy vấn nhiều space hay xếp chung điểm (đã chốt Q2); đổi hàng p-peokivdmox; tự làm phần đọc YAML/JSON của pkm (việc của repo pkm); sinh note Markdown từ YAML (Q6).
acceptance: xem §6 và §7; tiêu chí [core]/[debt-ok] đánh dấu khi owner chốt.
open (Q7; q- id ở §1): chặn phần nào xem §3.
authority: component-authority (mô hình sở hữu); cần một `fgos authority declare` cho component mới (Q4, beyond-the-rule).
```

# Search space: một khái niệm chung cho tìm kiếm ngữ nghĩa qua pkm

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-10): owner trả lời trong chat. Q1: không đặt ở component-authority (không phải việc của nó); semantic-search tự quản cấu hình của mình. Q3, Q4, Q5: đồng ý A. Q2: cần thảo luận thêm (phân tích ở §6.2). Q6: owner chưa hiểu câu hỏi, đã giải thích lại bằng lời thường (§5). Owner mở thêm chủ đề indexer: ai quản lý và khi nào index được dựng; shaper đã quét nguồn (F14-F18) và đặt Q7, Q8.

Câu trả lời trong chat chưa vào sổ câu hỏi owner: agent không được ghi câu trả lời thay owner (`fgos questions answer` từ chối khi có agent CLI trong cây tiến trình). Owner tự trả lời bằng lệnh ở §5 hoặc qua secretary.

| Câu | q- id | Trạng thái | Chặn |
|---|---|---|---|
| Q1 Nơi khai báo space | q-lt67lzxqcw | owner trả lời: cấu hình riêng của semantic-search | hình dạng sổ (§6.1) |
| Q2 Trình tự tìm qua nhiều space | q-vng5yaupnx | owner: A + danh mục space (§6.2.1) | (gỡ) |
| Q3 Đo trước | q-yi4a7tdsmv | owner: A | (đã gỡ) |
| Q4 T0-native `semantic-search` | q-ptc7phxteh | owner: A | (đã gỡ) |
| Q5 Ngưỡng riêng mỗi space | q-3pvpogzsq3 | owner: A | (đã gỡ) |
| Q6 Hàng authority thành note | q-ol56udorsr | owner: pkm đang được mở để tìm YAML/JSON (gần B) | (gỡ) |
| Q7 Ai sở hữu vòng đời index | q-mblyimhf4s | chờ | task gom glue, verb |
| Q8 Index được dựng khi nào | q-gz42sjjjhf | owner: A | (gỡ) |

Thứ tự task giữ như vòng 1 (Q3 A): đo recall authority trước; gom glue vào `semantic-search`; sổ khai báo + gỡ ngưỡng rows; space authority chỉ khi đo dương.

## 2. Mục tiêu & đề bài

Hôm nay pkm được link làm thư viện ở hai crate (documentation cho `fgos doc locate`, agent-context-engine cho rules và backlog rows), mỗi chỗ tự dựng SearchOptions/SessionConfig, vòng chờ ready, ánh xạ lỗi và quy tắc đường model; cùng một lần nâng pin phải sửa hai nơi. Backlog row p-peokivdmox muốn authority locate tìm theo nghĩa, tức là sẽ thành consumer thứ ba và index thứ tư. Owner chọn hướng C: một khái niệm "search space" hạng nhất. Một crate nhỏ tầng thấp là nơi duy nhất link pkm và mở db index; mỗi space khai báo một lần với mục đích (một câu hỏi nó trả lời), corpus, ngưỡng và cách chấm riêng, đường dẫn index suy từ id; chỉ model embedding dùng chung; truy vấn nhận SpaceId và không có truy vấn xuyên space; một test kiến trúc giữ cho crate khác không link pkm hay mở db index. Yêu cầu then chốt: các mục đích tìm kiếm không bao giờ nhoè vào nhau. Discussion này giữ riêng khỏi p-peokivdmox để hàng đó không phình; hàng đó chỉ là consumer đầu tiên được đánh giá.

## 3. Vấn đề rõ / chưa rõ

Sự thật đã kiểm với nguồn (đọc 2026-12-10):

| # | Sự thật | Nguồn |
|---|---|---|
| F1 | pkm tag v0.7.1 link làm thư viện ở hai crate; hai Cargo.toml cùng tag, feature `search` | `packages/documentation/rust/Cargo.toml` (dòng 11-14), `packages/agent-context-engine/rust/Cargo.toml` (dòng 19-20) |
| F2 | Pin phải đổi một lần cho cả hai crate; model và doctor fix `doc-locate-model-fetch` dùng chung | `docs/platform/documentation/subcomponents/document-identity/spec.md` (mục "Pin v0.7.1"), `docs/platform/agent-context-engine/spec.md` (dòng 131) |
| F3 | documentation dùng worker ngoài (`WorkerChoice::External`, fgOS khởi động qua cửa process), index trong `.fgos/runtime/doc-locate/` ngoài vault | `packages/documentation/rust/src/pkm.rs` dòng 42-50; spec document-identity mục "Every path is passed" |
| F4 | ACE dùng `WorkerChoice::Thread` và `SearchScope::Profile`; store sau cargo feature `store`, reader không link pkm | `packages/agent-context-engine/rust/src/store.rs` dòng 259, 263; `packages/agent-context-engine/rust/Cargo.toml` dòng 9-12 |
| F5 | Ba nhóm index riêng, view dưới `.fgos/runtime`: doc locate (graph_db, search_db), ACE rules (rules.db, search.db), ACE rows (rows.db, rows-search.db); authority sẽ là cái thứ tư | `pkm.rs` LocatePaths; `store.rs` StorePaths, `nearest_rows` |
| F6 | Glue trùng lặp: dựng SearchOptions/SessionConfig, vòng wait-ready có timeout (`BUILD_WAIT` 120 s, `SEARCH_WAIT` 180 s ở ACE; `wait_ready` ở documentation), ánh xạ lỗi pkm, đường model | `store.rs` dòng 20-31; `pkm.rs` dòng 103-115, 231 |
| F7 | Ghép nối chéo: `nearest_rows` dựng profile runtime `backlog-rows` và lấy ngưỡng từ profile RULES (`refuse_threshold(&paths.rule_profile)`, 0.93). Chưa từng đo trên rows: kế hoạch ghi "đo trên văn bản rules; rows dài hơn" và chỉ hứa ghi điểm thấy ở báo cáo phase 5 để chỉnh sau | `store.rs` dòng 611, 665; `plans/261130-0940-any-agent-row-and-planner-claim/plan.md` mục "Threshold carried over (D5)"; commit `5aa1ac01b2` |
| F8 | Tầng: component-authority T1-identity; yaml-document T0-native (lá native); ACE chỉ được phụ thuộc "tầng 3 trở xuống cộng pkm"; documentation T8-delivery; nguyên tắc 2 cấm authority phụ thuộc documentation | `packages/component-authority/model/components.yaml`; `docs/platform/agent-context-engine/spec.md` dòng 46; AGENTS.md "Design Principles" |
| F9 | `locate` của authority xếp hạng chỉ bằng chữ; đầu file ghi tìm theo nghĩa chờ cửa search của documentation; spec ghi ý định tích hợp (dòng 222). Mô hình có 51 hàng `- id:` | `packages/component-authority/rust/src/locate.rs` dòng 1-6; `docs/platform/component-authority/spec.md` dòng 222; đếm trên `components.yaml` |
| F10 | Cargo.toml gốc ghi: closure của pkm làm test binary 214 MB -> 114 MB sau khi cắt debug info; ACE đã chặn pkm sau feature `store` | `Cargo.toml` dòng 64; ACE Cargo.toml |
| F11 | doc locate có recall gate trên corpus ghim (91.7% / 95.8% và 67.0% / 92.0% tại top 3 / 10 trên pkm v0.7.0); đổi tầng thấp của nó có rủi ro hồi quy | spec document-identity mục "Regression set" |
| F12 | pkm index Markdown: crate đọc chỉ nhận đuôi `.md` (cần kiểm lại ở đúng tag v0.7.1 trước khi dựa vào) | `~/.cargo/git/checkouts/pkm-*/*/crates/pkm-core/src/vault/resolve.rs` dòng 47 |
| F14 | Index doc-locate: worker là tiến trình tách rời `fgos doc index run --dir <root>` (`spawn_detached`, log `worker.log`), pkm `writer.lock` giữ một worker mỗi corpus. Người kích hoạt: MỖI lần `fgos doc locate` gọi `ensure_worker` (khởi động nếu không có worker đang chạy), cùng `doc locate --eval` khi index chưa ready và `doc index status --wait`. Worker chạy tới khi rảnh thì thoát. Không có watcher, không dựng lúc commit/land | `apps/fgos/src/wiring/doc_locate.rs` dòng 256-295, 360, 630; `packages/documentation/rust/src/locate.rs` dòng 39, 193 |
| F15 | doc-locate có cửa vòng đời riêng: `fgos doc index status|stop|reset|run` và một hàng doctor con trỏ `doc-locate-index` (chỉ cảnh báo) cùng `doc-locate-model` + fix `doc-locate-model-fetch` | `src/cli/command-registry.mjs` dòng 2718; `packages/distribution/contracts/doctor-registry.v1.json` dòng 783-792 |
| F16 | Index rules của ACE: worker là THREAD trong tiến trình gọi (`worker_idle` 0), `refresh_every` 0 nên mỗi truy vấn dựng lại tăng dần trước. Người kích hoạt: `fgos internal context-engine check`, mà pre-commit gọi khi commit có rule unit (`core/instructions/`, `components/*/instructions/`, `domains/*/instructions/`); lần đầu dựng chờ tối đa `BUILD_WAIT` 120 s ngay trong commit. Index ở `.fgos/runtime/context-engine/rules.db` + `search.db` | `store.rs` dòng 250-275, 485; `apps/fgos/src/wiring/context_engine.rs` dòng 62-63, 244-280; `.githooks/pre-commit` dòng 666-729 |
| F17 | Index rows của ACE: cũng thread trong tiến trình, mở mỗi lần mở một hàng backlog (`near_duplicate` trong cửa portfolio, sau khi ghi file); ở `.fgos/runtime/context-engine/rows/` | `apps/fgos/src/wiring/portfolio.rs` dòng 1394, 1526, 1720-1745; `store.rs` dòng 665-680 |
| F18 | Hai index ACE không có verb status/stop/reset, không có hàng doctor; chỉ doc-locate có. Ba index, ba nơi kích hoạt, hai kiểu worker, một bộ cửa vòng đời | F14-F17 |
| F19 | pkm tự quét, fgOS không đẩy file. Worker search khi khởi động đối soát toàn bộ (stat mọi file, chỉ băm lại file đổi mtime hoặc cỡ), rồi theo dõi bằng `notify` (gom sự kiện theo lô, bão sự kiện thì đối soát lại) và đối soát định kỳ 60 s (30 s khi không đặt được watch). Worker chỉ theo dõi khi còn sống; nó thoát khi rảnh, lần khởi động sau đối soát lại (rẻ vì chỉ stat). Index graph (Session) dựng tăng dần theo `refresh_every`; ACE đặt 0 nên đối soát trước mỗi truy vấn | `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-vault/src/watch.rs` dòng 1-14; `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-search/src/worker/run.rs` dòng 7-28; `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-core/src/index.rs` dòng 18-21, `service.rs` dòng 871-885 |
| F20 | pkm có sẵn cửa đẩy file: `Search::sync(paths, wait)`, cho bên vừa ghi file đọc được ngay điều vừa ghi (worker nhận đường dẫn, phần chữ trước, nhúng sau). fgOS chưa gọi nó ở đâu | `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-core/src/search/mod.rs` dòng 283-295; `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-search/src/worker/sync.rs` dòng 1-12; `rg '\.sync\(' packages apps` không có lời gọi pkm |
| F21 | pkm giữ danh sách đã index ngay trong file SQLite của từng index, không có sổ riêng: db search có bảng `notes` (path, mtime, size, raw_hash, read_at), `chunks` (embed_hash, embedding_status pending/failed/xong), `note_vectors`, `index_failures`, `sync_requests`, `worker_status`; db graph có `nodes` (mtime, size) và `files` (hash, read_at). File nào thuộc phạm vi do luật chọn quyết: include/exclude glob của profile cộng `.gitignore` và `info/exclude`. fgOS chỉ truyền đường dẫn db và profile; xoá db là dựng lại từ đầu | `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-search/src/db/schema.rs` dòng 32-213; `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-core/src/index.rs` dòng 57-83; `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-vault/src/select.rs` dòng 1-60 |
| F22 | Không ai duy trì worker. doc-locate để mặc định `worker_idle` của pkm (600 s, fgOS không đặt): worker sống tới 10 phút sau lần dùng cuối, chỉ trong cửa sổ đó mới có theo dõi file. ACE đặt `worker_idle` 0 cho worker thread, thread chết theo tiến trình gọi. Ngoài cửa sổ 10 phút (và mọi lần gọi ACE), mỗi lần hỏi là một vòng stat toàn bộ phạm vi + so với db; Linux không giữ lịch sử thay đổi cho tiến trình đến sau. Đo vòng stat bằng `find` trên 9961 file: 0,03-0,10 s | `~/.cargo/git/checkouts/pkm-*/e4ff89b/crates/pkm-core/src/search/options.rs` dòng 9, 102-103, 122; `pkm.rs` `search_options` (không đặt worker_idle); `store.rs` dòng 260 |
| F13 | Prior art về "search space": `git log -S'row_thresholds'`/`'nearest_rows'` chỉ ra `5aa1ac01b2` (thêm tìm rows) và `bd54bb0168` (sửa rows bị hàng đóng chen). Không tìm thấy một khái niệm "space"/registry nào từng tồn tại rồi bị bỏ | git log |

Tái dùng: model dir và doctor fix chung; luật "một pin hai crate"; cách chặn feature `store` của ACE (mẫu cho feature gate); ý "hỏi theo note, không theo text" của `nearest_rows`. Còn thiếu: không có chỗ nào khai báo mục đích/corpus/ngưỡng của một index; không có test kiến trúc chặn crate khác link pkm; chưa đo recall hàng authority; chưa đo ngưỡng rows.

Điểm chưa rõ (bảng sống):

| # | Điểm | Trạng thái | Chặn |
|---|---|---|---|
| U1 | Nơi khai báo registry (q-lt67lzxqcw) | owner: cấu hình riêng của semantic-search; hình dạng cụ thể ở §6.1 (đề xuất của shaper) | task khai báo |
| U2 | Trình tự tìm qua nhiều space (q-vng5yaupnx, thay q-oploahyhep) | owner: bên hỏi giữ trình tự; danh mục space sinh từ khai báo | (gỡ) |
| U3 | Đo trước hay dựng trước (q-yi4a7tdsmv) | owner: đo trước | (gỡ) |
| U4 | Tên/tầng component (q-ptc7phxteh) | owner: T0-native `semantic-search` | (gỡ) |
| U5 | Ngưỡng riêng mỗi space (q-3pvpogzsq3) | owner: A; rows provisional 0.93 đến khi đo | (gỡ) |
| U6 | Hàng authority thành note (q-ol56udorsr) | owner: pkm tự đọc YAML/JSON; space authority index thẳng `components.yaml` sau khi nâng pin | task space authority chờ bản pkm đó |
| U7 | Crate chung phải hỗ trợ worker ngoài và thread mà không rò ra ngoài | rủi ro thiết kế, planner xử lý; cần một cổng "kiểu worker" trong khai báo | task crate |
| U8 | Kiểm lại F12 ở tag v0.7.1 | hết cần: pkm sẽ đọc YAML/JSON | (gỡ) |
| U9 | Ai sở hữu vòng đời index (q-mblyimhf4s) | mở; tạm A: semantic-search, một cửa cho mọi space | task gom glue |
| U10 | Index dựng khi nào (q-gz42sjjjhf) | owner: A, kiểm thay đổi khi có người hỏi; `worker_idle` là trường khai báo của space | (gỡ) |
| U11 | Luật cài đặt: khoá config mới phải vào `core/config-standard` | đối chiếu với Q1 ở §6.1: khai báo space là hợp đồng code của component, không phải khoá người dùng chỉnh | §6.1 |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng | Ngày |
|---|---|---|---|
| (D-ID mint lúc settle) | Q3: đo recall hàng authority trước, ngoài cây repo, rồi mới quyết space authority | 2 | 2026-12-10 |
| (D-ID mint lúc settle) | Q4: component mới T0-native, id `semantic-search`, là crate duy nhất link pkm | 2 | 2026-12-10 |
| (D-ID mint lúc settle) | Q5: mỗi space khai ngưỡng riêng kèm bằng chứng đo hoặc nhãn provisional; rows hết mượn ngưỡng rules | 2 | 2026-12-10 |
| (D-ID mint lúc settle) | Q2: crate chỉ có truy vấn một space; tìm nhiều space là gọi lần lượt từng space, không xếp chung điểm | 3 | 2026-12-10 |
| (D-ID mint lúc settle) | Q2: trình tự tìm do bên hỏi (skill/workflow) giữ; mỗi space khai `question` và `door` (`internal` nếu chỉ cổng ghi dùng); cửa vòng đời liệt kê danh mục space từ cùng file khai báo; agent hỏi qua cửa của component chủ, không gọi semantic-search trực tiếp | 5 | 2026-12-10 |
| (D-ID mint lúc settle) | Q6: không sinh note Markdown từ YAML; space authority index thẳng `components.yaml` khi pkm (đang làm ngoài repo này) đọc được YAML/JSON; nâng pin là phụ thuộc của riêng task space authority, chạy lại recall gate doc locate khi nâng | 6 | 2026-12-10 |
| (D-ID mint lúc settle) | Q8: index chỉ được kiểm và cập nhật khi có người hỏi; không daemon, không watcher thường trực, không làm ấm sau land; mỗi space khai kiểu worker (external/thread) và thời gian rảnh (`worker_idle`) | 9 | 2026-12-10 |
| (D-ID mint lúc settle) | Q1 (hướng): khai báo space không nằm ở component-authority; semantic-search tự giữ cấu hình của nó | 2 | 2026-12-10 |

## 5. Q&A log

- 2026-12-10 17:0x (Asia/Saigon), vòng 1. Shaper đọc: reading-map không cần (nguồn đã đủ chỉ rõ), hai spec, store.rs, pkm.rs, locate.rs, p-peokivdmox, kế hoạch 261130, lịch sử git của `nearest_rows`. Đặt sáu câu hỏi vào sổ owner (xem §1). Chưa có trả lời.
- 2026-12-10 19:0x, vòng 9. Owner: "ok A" cho Q8. Ghi vào sổ: `fgos questions answer q-gz42sjjjhf --option A`. Còn Q7.
- 2026-12-10 18:5x, vòng 8. Owner: "nhưng chúng ta đâu có duy trì worker". Đúng (F22): ngoài 10 phút sau lần locate cuối, và với mọi lần gọi ACE, mỗi câu hỏi trả một vòng stat toàn phạm vi (vài chục ms cho vài nghìn file). Shaper sửa lại cách nói ở vòng 7 cho chính xác.
- 2026-12-10 18:4x, vòng 7. Owner hỏi giải thích Q8, lần index thứ hai có nhanh như lần đầu, và pkm giữ danh sách index ở đâu. Shaper trả lời từ spec (dựng đầu 9-19 phút, gọi lạnh ~10 s, rules ~5 s) và mã pkm (tăng dần theo mtime/cỡ, dùng lại vector theo embed_hash; danh sách nằm trong db từng index, F21). Chưa kiểm: mỗi worktree có index riêng không (giao planner trong task đo). Q7, Q8 còn chờ.
- 2026-12-10 18:2x, vòng 6. Owner: "Q6: đang làm pkm để cho phép search yaml/json." Chốt Q6 (gần phương án B, việc ở repo pkm). Owner hỏi thêm: index nhận thay đổi kiểu fgOS đẩy file hay pkm tự quét? Shaper đọc pkm v0.7.1 (F19, F20): pkm tự quét (đối soát mtime/cỡ + watcher + định kỳ 60 s khi worker còn sống); có cửa `sync(paths)` để đẩy file nhưng fgOS chưa dùng. Ghi vào sổ: `fgos questions answer q-ol56udorsr --option B`.
- 2026-12-10 18:1x, vòng 5. Owner: "ok theo đề xuất cho Q2". Chốt Q2 = A + §6.2.1. Danh mục nằm trên cửa vòng đời của Q7; nếu Q7 chọn B thì danh mục cần chỗ khác (planner hỏi lại). Owner tự ghi: `fgos questions answer q-vng5yaupnx --option A`.
- 2026-12-10 18:0x, vòng 4. Owner: "Q2: làm sao bên dùng biết có thể hỏi gì?" Shaper đối chiếu help của `doc locate`/`authority locate` và chỗ skill nhắc verb; đề xuất danh mục space sinh từ khai báo (§6.2.1), gắn vào cửa Q7, không thêm cơ chế.
- 2026-12-10 17:5x, vòng 3. Owner: "Q2: A hay B thì như nhau, B là gọi A theo trình tự thôi, quan trọng là trình tự nào." Shaper chốt API một space, tìm trình tự đang có (authority → doc trong skill), đặt lại Q2 thành câu về nơi giữ trình tự (§6.2), thay q-oploahyhep.
- 2026-12-10 17:3x, vòng 2. Owner (chat): "Q1 không thể đặt trong component-authority vì đó không phải nhiệm vụ của nó; semantic search có thể có cấu hình riêng. Q3, Q4, Q5 ok. Chưa hiểu Q6. Q2 cần thảo luận thêm. Cần thảo luận về indexer: ai đang quản lý và kích hoạt index khi nào?" Shaper quét nguồn (F14-F18). Lệnh owner tự ghi vào sổ: `fgos questions answer q-yi4a7tdsmv --option A`, `... q-ptc7phxteh --option A`, `... q-3pvpogzsq3 --option A`, và Q1 bằng câu trả lời riêng.
  - Q6 nói lại bằng lời thường: pkm chỉ đọc file Markdown `.md`. Danh sách component (51 hàng) nằm trong MỘT file YAML (`components.yaml`), không phải Markdown. Muốn tìm hàng authority theo nghĩa thì phải biến mỗi hàng thành một "trang" pkm đọc được. A: fgOS tự sinh mỗi hàng thành một file `.md` nhỏ trong `.fgos/runtime/` (ngoài Git, sinh lại khi YAML đổi), rồi cho pkm index thư mục đó. B: dạy pkm đọc thẳng YAML (sửa pkm, đổi pin; ngoài phạm vi). Câu hỏi chỉ có nghĩa nếu bước đo (Q3) cho thấy tìm theo nghĩa giúp ích; nếu đo âm thì bỏ luôn.
- 2026-12-10 17:1x, head session khởi động: sáu câu vẫn open, chưa có trả lời; sửa bảng U2-U6 cho đúng q- id. Không có vòng mới.

## 6. Thiết kế đã chốt {#design}

(Chưa chốt; đây là hình dạng đề xuất, sẽ viết lại đầy đủ sau câu trả lời.)

```mermaid
flowchart TD
  M[Mo hinh: khai bao space] --> S[crate semantic-search T0]
  S -->|duy nhat link pkm| P[pkm + model embedding dung chung]
  D[documentation T8] -->|SpaceId doc-locate| S
  A[agent-context-engine T3] -->|SpaceId rules, rows| S
  C[component-authority T1] -.->|SpaceId authority-rows, neu do co loi| S
  S --> I1[(doc-locate db)]
  S --> I2[(rules db)]
  S --> I3[(rows db)]
  S -.-> I4[(authority-rows db)]
```

- Một space = id, component chủ, mục đích (một câu), corpus (vault + include + loại note), ngưỡng và cách chấm riêng kèm nguồn đo (hoặc nhãn provisional), kiểu worker (External hoặc Thread). Đường dẫn index suy ra từ id dưới `.fgos/runtime/search-spaces/<id>/`; người gọi không truyền đường dẫn.
- Cửa truy vấn nhận SpaceId; không có hàm nhiều space.
- Crate T0-native, pkm + ONNX sau cargo feature; consumer không bật feature thì không link pkm (như ACE `store`).
- Test kiến trúc: không crate nào ngoài crate này có pkm trong dependency, không mở db index.
- Hợp nhất code, không hợp nhất dữ liệu: vẫn một db mỗi space. Db đã có sẵn đổi vị trí khi chuyển consumer thì index dựng lại (là view, L3).
- Vì sao khác "một index lớn": cosine chỉ có nghĩa trong corpus đã đo; trộn corpus làm ngưỡng mất nghĩa (F7 là ví dụ).

### 6.1 Cấu hình space thuộc semantic-search (Q1)

Đề xuất của shaper trong hướng owner chọn: danh sách space là dữ liệu do component `semantic-search` sở hữu, một file khai báo nằm cạnh crate (vd `packages/semantic-search/spaces.yaml`), crate đọc và kiểm khi khởi động; component chủ của từng space (documentation, ACE, sau này authority) thêm hàng của mình vào file đó qua review, không giữ bản sao. Đây là hợp đồng code (mục đích, corpus, ngưỡng đo, kiểu worker), không phải khoá người dùng chỉnh, nên không vào `core/config-standard` (luật cài đặt chỉ bắt khoá config mới vào đó). Nếu sau này có núm người dùng chỉnh thật (vd tắt tìm theo nghĩa), núm đó mới vào config-standard dưới nhánh `semanticSearch`. `docLocate.modelSource` hiện có chuyển thành khoá của semantic-search khi gom glue (L10: chuyển mọi chỗ dùng, xoá tên cũ).

### 6.2 Trình tự tìm qua nhiều space (Q2, vòng 3)

Owner (vòng 3): A hay B như nhau, B chỉ là gọi A theo trình tự; điều quan trọng là trình tự nào. Đã chốt theo đó: crate chỉ có truy vấn một space; không có hàm nhiều space và không bao giờ xếp chung điểm của hai space (cosine không so được giữa hai corpus). Câu còn mở là ai quyết trình tự và trình tự được viết ở đâu.

Sự thật: hôm nay đã có một trình tự viết bằng chữ trong skill. Skill shaping và cửa ghi tài liệu bảo hỏi `fgos authority locate` trước (component nào sở hữu), rồi `fgos doc locate` (đoạn tài liệu nào mang nội dung đó); reading-map cũng đặt authority trước spec (`core/skills/fgos-shaping/SKILL.md` dòng 128; `core/skills/_shared/write-door.md` dòng 20; `docs/reading-map.md` dòng 62-63). Đây không phải "space 1 không có thì thử space 2": mỗi bước trả lời một câu hỏi khác, và câu trả lời trước thu hẹp câu sau (component chủ cho ra vùng `--area` để doc locate tìm trong đó). Một chuỗi điển hình: ai sở hữu X (authority) → X được viết ở đâu (docs) → luật nào chạm X (rules) → đã có hàng backlog cho X chưa (rows).

Phương án (q- id ở §1):
- A. Trình tự thuộc bên hỏi: mỗi skill hay workflow sở hữu một việc thì viết chuỗi của việc đó (như write door hôm nay) và tự quyết khi nào dừng. Crate T0 không biết mục đích của tầng trên (nguyên tắc 2). Đề xuất.
- B. semantic-search khai các chuỗi có tên (route = danh sách space + luật dừng) trong cấu hình của nó; bên hỏi gọi theo tên route. Mọi trình tự nằm một chỗ, nhưng T0 phải mã hoá quy trình của tầng trên, và "câu trả lời trước thu hẹp câu sau" khó viết bằng một danh sách tĩnh, dễ thành một ngôn ngữ workflow nhỏ.
- C. Tự chọn trình tự theo câu hỏi (phân loại). Không đề xuất: đoán mò, khó kiểm.

#### 6.2.1 Bên dùng biết hỏi được gì bằng cách nào (vòng 4)

Owner hỏi: "làm sao bên dùng biết có thể hỏi gì?" Sự thật: hôm nay mỗi space chỉ được hỏi qua cửa của component chủ, không ai gọi pkm hay index trực tiếp. `fgos doc locate` (documentation) và `fgos authority locate` (component-authority, hiện chỉ so chữ) tự mô tả trong help; index rules và rows không có cửa hỏi cho agent, chỉ được cổng ghi dùng bên trong (pre-commit, mở hàng backlog). Agent biết hỏi gì nhờ help và nhờ skill nhắc tên verb (`fgos-shaping` dòng 128, `write-door.md` dòng 20).

Đề xuất của shaper (không thêm cơ chế ngoài Q7):
- Khai báo mỗi space mang thêm hai trường: `question` (câu nó trả lời, lời thường, vd "tài liệu nào đã chứa ý này?") và `door` (verb phục vụ, vd `fgos doc locate`), hoặc `door: internal` khi chỉ cổng ghi dùng (rules, rows).
- Cửa vòng đời của Q7 khi gọi không kèm `--space` liệt kê mọi space: id, câu hỏi, cửa, trạng thái index. Đó là danh mục "hỏi được gì", sinh từ cùng file khai báo (nguyên tắc 7: một nguồn), không có danh sách thứ hai viết tay.
- Skill nào cần một chuỗi (Q2 A) trỏ tới danh mục đó thay vì chép lại; help của từng verb vẫn là mô tả chi tiết.
- Bên dùng hỏi qua cửa của component chủ, không gọi semantic-search trực tiếp: cửa chủ còn làm phần riêng của nó (doc locate kiểm vùng `--area`, gom mention; authority locate xếp tên chuẩn trước). semantic-search là tầng dưới, không phải cửa cho agent.

### 6.3 Indexer: hiện trạng và hướng (Q7, Q8)

Hiện trạng (F14-F18): không ai "quản lý" index theo nghĩa chung. Mỗi consumer tự mở index đúng lúc nó cần trả lời:

| Index | Kiểu worker | Ai kích hoạt, khi nào | Cửa vòng đời |
|---|---|---|---|
| doc-locate | tiến trình tách rời `fgos doc index run` | mỗi `fgos doc locate` khởi động worker nếu chưa chạy; worker bắt kịp rồi thoát khi rảnh | `fgos doc index status/stop/reset`, doctor con trỏ |
| ACE rules | thread trong tiến trình gọi | pre-commit khi commit có rule unit (`context-engine check`), dựng tăng dần mỗi lần | không có |
| ACE rows | thread trong tiến trình gọi | mỗi lần mở một hàng backlog | không có |

fgOS không có watcher, không dựng sau land, không dựng sẵn; nhưng bên trong worker search, pkm tự theo dõi file và đối soát định kỳ khi worker còn sống (F19). pkm có cửa `sync(paths)` để bên vừa ghi đẩy file cho đọc ngay (F20), fgOS chưa dùng; cổng mở hàng backlog (ghi file rồi hỏi gần nghĩa) là chỗ dùng tự nhiên nếu sau này cần. Cái giá: lần dựng đầu (hoặc sau `reset`, sau đổi pin) rơi vào đúng lúc người dùng đang chờ, trong commit (tới 120 s) hay trong lệnh mở hàng; và hai index ACE không xem/dừng/dựng lại được.

Hướng đề xuất (chờ Q7, Q8):
- Q7: `semantic-search` sở hữu vòng đời index của MỌI space: một cửa `status/stop/reset/run --space <id>` thay `fgos doc index ...` (L10: chuyển người gọi, xoá verb cũ, có changelog), một hàng doctor con trỏ cho mọi space. Consumer chỉ gọi truy vấn.
- Q8: giữ kích hoạt lười theo truy vấn như hôm nay (không thêm daemon hay watcher, RUL104); cách giữ tươi là một trường của khai báo space: `worker: external` (corpus lớn, như doc-locate) hay `thread` (corpus nhỏ, như rules/rows). Nếu sau này lần dựng đầu trong commit thành phiền, thêm "làm ấm" như một quyết định riêng.

## 7. Danh mục hạng mục / task {#tasks}

Đều là đề xuất; hàng backlog do owner chọn, shaper không ghi. Tất cả KHÔNG thuộc p-peokivdmox.

### Task: đo recall hàng authority {#task-measure-authority-recall}
Mục tiêu: bộ câu hỏi vàng trên 51 hàng, so locate chữ với hybrid trên profile tạm ngoài cây repo (trước khi pkm đọc YAML thì dùng bản Markdown tạm sinh ngoài repo làm vật thay, không thành code sản phẩm); kết luận giữ hay bỏ p-peokivdmox. D-ID: chờ Q3, Q6. Verify nháp: báo cáo đo có top-3/top-10 cạnh nhau. Là đầu vào cho các task sau.

### Task: gom glue hai consumer vào crate chung {#task-gather-pkm-glue}
Mục tiêu: crate T0-native `semantic-search` chỉ nó link pkm; documentation và ACE chuyển sang; xoá glue trùng; recall gate doc locate giữ nguyên số; nếu Q7 A thì cửa vòng đời index chung thay `fgos doc index`. Q4 đã trả lời (declare được); chờ Q7, Q8. Verify nháp: `cargo test --workspace`, `fgos doc locate --eval` trên corpus ghim không giảm, test kiến trúc mới. Hàng backlog đề xuất: "Gom mọi glue pkm vào một crate semantic-search; documentation và ACE là consumer (area: component-authority hoặc documentation)".

### Task: sổ khai báo space và test kiến trúc {#task-space-registry}
Mục tiêu: file khai báo do semantic-search sở hữu (§6.1) + loader + luật "không crate nào khác link pkm / mở db". Q1 đã có hướng; chờ Q2. Hàng đề xuất: "Khai báo search space một lần, đường dẫn index suy từ id".

### Task: gỡ ghép nối ngưỡng rows-dùng-rules và đo rows {#task-row-threshold}
Mục tiêu: rows khai ngưỡng riêng (provisional 0.93 đến khi đo), `nearest_rows` hết đọc profile rules. Chờ Q5. Hàng đề xuất: "Đo ngưỡng near-duplicate của backlog rows trên backlog thật và gỡ mượn ngưỡng rules".

### Task: space authority-rows {#task-authority-space}
Mục tiêu: nếu đo dương và pkm đã đọc được YAML, nâng pin (một lần, chỉ crate semantic-search), space thứ tư index thẳng `components.yaml`, `authority locate` hybrid; recall gate doc locate chạy lại sau nâng pin. Đây chính là p-peokivdmox làm trên nền C; chỉ làm khi task đo dương. Chờ Q3, Q6.

Quan hệ: task đo độc lập; gom glue và sổ khai báo cùng nằm trên crate, chạy theo thứ tự crate trước, sổ sau; ngưỡng rows sau sổ; space authority cuối. Pin pkm không đổi ở bất kỳ task nào.

## Còn mở cho owner

Q7 (§6.3). Mỗi câu có mặc định; im lặng thì áp mặc định và ghi tạm thời (provisional).
