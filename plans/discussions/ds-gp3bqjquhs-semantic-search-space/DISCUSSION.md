---
id: ds-gp3bqjquhs
title: "Search space là khái niệm chung cho mọi tìm kiếm dựa trên pkm (hướng C của owner)"
status: settled
source:
  - p-peokivdmox
created: 2026-12-10
planner: head:planner-ds-gp3bqjquhs
host: fg-server-sqs7es
---

discussion: settled

```txt
HAND-OFF (planner)
discussion: settled
source: owner 2026-12-10 (hướng C), backlog p-peokivdmox (giữ nguyên, chỉ là consumer được đánh giá, RUL104)
plan status: owner order 2026-12-10 "plan là draft": planner viết plan ở trạng thái draft, không đưa lên ready.
outcome: component T0-native `semantic-search` là crate DUY NHẤT link pkm và mở db index. Nó tự giữ file khai báo space (SS-D1). Mỗi space khai một lần: id, component chủ, câu hỏi nó trả lời, cửa phục vụ, corpus (profile), ngưỡng kèm nguồn đo, kiểu worker và worker_idle; đường dẫn index suy từ id. Truy vấn nhận một SpaceId (SS-D4). semantic-search sở hữu vòng đời index của mọi space qua một cửa (SS-D7); index chỉ kiểm khi có người hỏi (SS-D8). documentation và ACE là consumer; authority là consumer thứ tư chỉ khi đo dương và pkm có đơn vị theo phần tử list và tìm theo độ mịn unit (SS-D2, SS-D6).
constraints: nguyên tắc 2 (tầng thấp không biết tầng trên); pkm + ONNX sau cargo feature, consumer không bật thì không link (mẫu feature `store` của ACE); pin pkm không đổi trừ task space authority; gom code, không gom dữ liệu (mỗi space một db); recall gate doc locate không hồi quy; RUL104; L10 (chuyển mọi người gọi, xoá đường cũ cùng đợt: `fgos doc index`, hàng doctor `doc-locate-index`, khoá `docLocate.modelSource`); luật cài đặt (khoá config mới chỉ khi là núm người dùng chỉnh, có changelog.d cho đổi verb).
non-goals: hàm truy vấn nhiều space hay xếp chung điểm; daemon/watcher thường trực hay làm ấm sau land; sinh note Markdown hay mỗi hàng một file từ YAML; tự làm đơn vị theo phần tử list và tìm theo độ mịn unit của pkm (việc của repo pkm); mở rộng hàng p-peokivdmox.
acceptance: §7 "Tiêu chí nghiệm thu", mỗi tiêu chí đánh [core]/[debt-ok] (đề xuất của shaper theo câu trả lời của owner; owner sửa được khi duyệt plan draft).
open: không còn. Cả sáu câu đã `answered` trong sổ (cập nhật 2026-12-11; Q1 ghi là option C kèm text nói rõ đó là file khai báo cạnh crate, SS-D1, không phải const Rust); q-ptc7phxteh đã có nên `fgos authority declare` cho `semantic-search` không còn bị chặn. Space authority chờ bản pkm có đơn vị theo phần tử list và tìm theo độ mịn unit (owner 2026-12-14, xem SS-D6).
authority: chưa có hàng nào sở hữu (locate vòng 1); declare component `semantic-search` (T0-native) do planner/lead chạy với --approved-by q-ptc7phxteh.
```

# Search space: một khái niệm chung cho tìm kiếm ngữ nghĩa qua pkm

## 1. Trạng thái hiện tại

Settled 2026-12-10 sau 10 vòng. Owner chốt Q1-Q8 trong chat (§5); quyết định ở §4 (SS-D1 đến SS-D8), thiết kế ở §6, task và tiêu chí ở §7. Owner dặn plan đi ở trạng thái draft. Sổ câu hỏi đã đủ: cả sáu câu `answered` (cập nhật 2026-12-11). Q4 đã có trong sổ nên `authority declare` không còn bị chặn.

| Câu | q- id | Chốt | Sổ |
|---|---|---|---|
| Q1 Nơi khai báo space | q-lt67lzxqcw | SS-D1 | answered C + text (file khai báo cạnh crate) |
| Q2 Trình tự tìm qua nhiều space | q-vng5yaupnx | SS-D4, SS-D5 | acked |
| Q3 Đo trước | q-yi4a7tdsmv | SS-D2 | answered A |
| Q4 T0-native `semantic-search` | q-ptc7phxteh | SS-D3 | answered A |
| Q5 Ngưỡng riêng mỗi space | q-3pvpogzsq3 | SS-D9 | answered A |
| Q6 Authority và YAML | q-ol56udorsr | SS-D6 | acked |
| Q7 Vòng đời index | q-mblyimhf4s | SS-D7 | answered A |
| Q8 Index dựng khi nào | q-gz42sjjjhf | SS-D8 | answered A |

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
| U6 | Hàng authority thành note (q-ol56udorsr) | owner: pkm tự đọc YAML/JSON; 2026-12-14: pkm v0.8.0 đọc cả file thành một note nên cần đơn vị theo phần tử list; space authority index thẳng `components.yaml` sau khi nâng pin | task space authority chờ bản pkm đó |
| U7 | Crate chung phải hỗ trợ worker ngoài và thread mà không rò ra ngoài | rủi ro thiết kế, planner xử lý; cần một cổng "kiểu worker" trong khai báo | task crate |
| U8 | Kiểm lại F12 ở tag v0.7.1 | hết cần: pkm sẽ đọc YAML/JSON | (gỡ) |
| U9 | Ai sở hữu vòng đời index (q-mblyimhf4s) | mở; tạm A: semantic-search, một cửa cho mọi space | task gom glue |
| U10 | Index dựng khi nào (q-gz42sjjjhf) | owner: A, kiểm thay đổi khi có người hỏi; `worker_idle` là trường khai báo của space | (gỡ) |
| U11 | Luật cài đặt: khoá config mới phải vào `core/config-standard` | đối chiếu với Q1 ở §6.1: khai báo space là hợp đồng code của component, không phải khoá người dùng chỉnh | §6.1 |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng giữ | Nguồn |
|---|---|---|---|
| SS-D1 | Khai báo space không nằm ở component-authority (không phải việc của nó). `semantic-search` tự giữ một file khai báo cạnh crate; component chủ thêm hàng của mình qua review. Đây là hợp đồng code, không vào `core/config-standard`; chỉ núm người dùng chỉnh thật mới vào đó | 2-10 | owner vòng 2 (Q1) |
| SS-D2 | Đo recall hàng authority (chữ so với hybrid) trước, ngoài cây repo; space authority chỉ làm khi đo dương | 2-10 | owner vòng 2 (Q3 A) |
| SS-D3 | Component mới T0-native, id `semantic-search`, là crate duy nhất link pkm và mở db index; một test kiến trúc giữ điều đó | 2-10 | owner vòng 2 (Q4 A) |
| SS-D4 | Truy vấn nhận đúng một SpaceId; tìm nhiều space là gọi lần lượt; không bao giờ xếp chung điểm của hai space | 3-10 | owner vòng 3 |
| SS-D5 | Trình tự tìm do bên hỏi (skill/workflow) giữ. Mỗi space khai `question` và `door` (`internal` khi chỉ cổng ghi dùng); cửa vòng đời không kèm `--space` liệt kê danh mục từ cùng file khai báo; agent hỏi qua cửa của component chủ, không gọi semantic-search trực tiếp | 5-10 | owner vòng 5 |
| SS-D6 | Không sinh note Markdown hay tách file từ YAML; space authority index thẳng `components.yaml` khi pkm (làm ở repo pkm) có span và `units` theo phần tử list (khai ở type) và tìm theo độ mịn `unit` (sửa 2026-12-14, hướng A của owner; yêu cầu: `plans/261210-1810-semantic-search-space/reports/pkm-request-record-units.md`); nâng pin là phụ thuộc riêng của task space authority, kèm chạy lại recall gate doc locate | 6-10 | owner vòng 6 |
| SS-D7 | `semantic-search` sở hữu vòng đời index của mọi space qua một cửa `status/stop/reset/run --space <id>`, thay `fgos doc index` (verb cũ xoá, có changelog), một hàng doctor con trỏ cho mọi space | 2-10 (đề xuất), owner chọn vòng 10 | owner vòng 10 (Q7 A) |
| SS-D8 | Index chỉ được kiểm và cập nhật khi có người hỏi; không daemon, watcher thường trực hay làm ấm sau land; mỗi space khai kiểu worker (external/thread) và `worker_idle` | 7-10 | owner vòng 9 (Q8 A) |
| SS-D9 | Mỗi space khai ngưỡng riêng kèm bằng chứng đo hoặc nhãn provisional; rows hết mượn ngưỡng rules (provisional 0.93 tới khi đo) | 2-10 | owner vòng 2 (Q5 A) |

## 5. Q&A log

- 2026-12-10 17:0x (Asia/Saigon), vòng 1. Shaper đọc: reading-map không cần (nguồn đã đủ chỉ rõ), hai spec, store.rs, pkm.rs, locate.rs, p-peokivdmox, kế hoạch 261130, lịch sử git của `nearest_rows`. Đặt sáu câu hỏi vào sổ owner (xem §1). Chưa có trả lời.
- 2026-12-14 12:4x, vòng 11 (planner head, chat). pkm v0.8.0 đã đọc YAML/JSON nhưng một file là một note (gốc list thành R0), nên `components.yaml` 51 hàng không xếp hạng theo hàng được. Owner bác tách mỗi hàng một file (chắp nối, nổ file), cho phép đề nghị pkm đổi. Advisor độc lập (`plans/261210-1810-semantic-search-space/reports/advice-pkm-record-units.md`): đừng thêm "note bản ghi" ở profile; mở rộng khái niệm pkm đã có (span theo phần tử list, `units` khai ở type, tìm theo độ mịn `unit`). Owner: "ok A". SS-D6 sửa lời theo đó; yêu cầu gửi pkm: `plans/261210-1810-semantic-search-space/reports/pkm-request-record-units.md`.
- 2026-12-10 19:1x, vòng 10. Owner: "q7: a. vấn đề plan là draft nha". Chốt Q7 (SS-D7) và lệnh: plan viết ở trạng thái draft. Shaper đặt ID SS-D1 đến SS-D9 (mọi điểm đã giữ qua nhiều vòng), viết lại §6, đặt tiêu chí [core]/[debt-ok] ở §7, chuyển discussion sang settled. Declare component để planner/lead chạy (ngoài plans/discussions, cần q-ptc7phxteh trong sổ).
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

```mermaid
flowchart TD
  F[spaces file, chu: semantic-search] --> S[crate semantic-search T0-native]
  S -->|duy nhat link pkm| P[pkm + model embedding dung chung]
  D[documentation T8: fgos doc locate] -->|SpaceId doc-locate| S
  A[agent-context-engine T3: rules check, mo hang backlog] -->|SpaceId rules, rows| S
  C[component-authority T1: fgos authority locate] -.->|SpaceId authority, neu do duong va pkm co don vi theo phan tu list| S
  L[cua vong doi: status, stop, reset, run --space] --> S
  S --> I1[(doc-locate db)]
  S --> I2[(rules db)]
  S --> I3[(rows db)]
  S -.-> I4[(authority db)]
```

**Một space** là một hàng trong file khai báo do `semantic-search` sở hữu (SS-D1): `id`, `owner` (component chủ), `question` (câu nó trả lời, lời thường), `door` (verb phục vụ hoặc `internal`), `corpus` (vault + include/exclude, tức profile pkm), `threshold` kèm nguồn đo hoặc `provisional` (SS-D9), `worker` (`external` cho corpus lớn, `thread` cho corpus nhỏ) và `worker_idle` (SS-D8). Đường dẫn index suy từ id dưới `.fgos/runtime/search-spaces/<id>/`; người gọi không truyền đường dẫn. Danh sách file đã index nằm trong chính db của space (F21), nên không có sổ thứ hai.

**Truy vấn** nhận một SpaceId (SS-D4). Bên dùng hỏi qua cửa của component chủ (`fgos doc locate`, sau này `fgos authority locate`); cửa chủ giữ phần việc riêng (vùng `--area`, mention, xếp tên chuẩn). Trình tự qua nhiều space là của bên hỏi (SS-D5), ví dụ write door: authority → doc.

**Vòng đời index** (SS-D7): một cửa `status/stop/reset/run --space <id>`; không kèm `--space` thì liệt kê danh mục space (id, question, door, trạng thái index). Cửa này thay `fgos doc index`; hàng doctor `doc-locate-index` thành một hàng con trỏ cho mọi space; fix tải model giữ nguyên chủ là semantic-search.

**Độ tươi** (SS-D8): không ai giữ worker sống. Mỗi lần hỏi, pkm đối soát phạm vi bằng stat (vài chục ms cho vài nghìn file, F22) rồi chỉ xử lý file đổi, dùng lại vector theo `embed_hash` (F19, F21). Dựng lại từ đầu chỉ khi db mất/reset, đổi model, hay nâng pin có đổi schema. Cửa `sync(paths)` của pkm (F20) để ngỏ cho cổng ghi nếu sau này cần.

**Tầng và đóng gói** (SS-D3): crate T0-native, pkm + ONNX sau cargo feature; consumer không bật feature thì không link (như ACE `store`). Test kiến trúc: không crate nào khác có pkm trong dependency hay mở db index.

**Gom code, không gom dữ liệu**: mỗi space một db. Cosine chỉ có nghĩa trong corpus đã đo, nên trộn corpus làm ngưỡng mất nghĩa (F7). Đổi vị trí db khi chuyển consumer làm index dựng lại một lần (là view, L3; doc-locate mất 9-19 phút trên corpus fgOS); planner chọn chuyển file db sang chỗ mới hay chấp nhận dựng lại, và ghi lý do.

**Authority** (SS-D2, SS-D6): đo trước trên bản Markdown tạm ngoài repo; nếu dương và pkm có đơn vị theo phần tử list và tìm theo độ mịn unit, nâng pin một lần (chỉ crate semantic-search link pkm), thêm space `authority` index thẳng `components.yaml`, `authority locate` thành hybrid, chạy lại recall gate doc locate.

## 7. Danh mục hạng mục / task {#tasks}

Hàng backlog do secretary mở, shaper không ghi. Không task nào thuộc p-peokivdmox; task cuối là p-peokivdmox làm trên nền này. Plan đi ở trạng thái draft (owner).

### Task: đo recall hàng authority {#task-measure-authority-recall}
Bộ câu hỏi vàng trên 51 hàng; so `authority locate` chữ với hybrid trên profile tạm ngoài cây repo, dùng bản Markdown tạm làm vật thay tới khi pkm có đơn vị theo phần tử list và tìm theo độ mịn unit; ghi thêm thời gian lần hỏi đầu (SS-D8) và kiểm mỗi worktree có index riêng không. D-ID: SS-D2, SS-D6. Độc lập, chạy trước. Verify nháp: báo cáo đo có top-3/top-10 cạnh nhau và kết luận giữ/bỏ p-peokivdmox.

### Task: crate semantic-search và chuyển hai consumer {#task-gather-pkm-glue}
Declare component, tạo crate T0-native sau feature, file khai báo với ba space (doc-locate, rules, rows), chuyển documentation và ACE, xoá glue trùng, test kiến trúc, cửa vòng đời thay `fgos doc index`, hàng doctor chung, khoá model chuyển chủ, spec mới + cập nhật spec documentation và ACE, changelog.d. D-ID: SS-D1, SS-D3, SS-D4, SS-D5, SS-D7, SS-D8. Sau task đo không bắt buộc (song song được). Verify nháp: `cargo test --workspace`, `npm test`, `fgos doc locate --eval` trên corpus ghim không giảm, test kiến trúc mới đỏ khi thêm pkm vào crate khác.

### Task: gỡ ghép nối ngưỡng rows {#task-row-threshold}
Space rows khai ngưỡng riêng (provisional 0.93), `nearest_rows` hết đọc profile rules; sau đó đo trên backlog thật và thay số provisional. D-ID: SS-D9. Sau task crate. Verify nháp: test của `nearest_rows` dùng ngưỡng từ khai báo rows; báo cáo đo ngưỡng.

### Task: space authority {#task-authority-space}
Chỉ khi task đo dương và pkm có đơn vị theo phần tử list và tìm theo độ mịn unit: nâng pin, space `authority` trên `components.yaml`, `authority locate` hybrid, chạy lại recall gate. D-ID: SS-D2, SS-D6. Cuối cùng; chính là p-peokivdmox.

### Tiêu chí nghiệm thu

Đánh dấu là đề xuất của shaper theo câu trả lời của owner; owner sửa khi duyệt plan draft.

1. [core] Chỉ crate `semantic-search` có pkm trong dependency và mở db index; một test kiến trúc đỏ khi crate khác làm vậy.
2. [core] documentation và ACE gọi `semantic-search`; glue trùng (SearchOptions/SessionConfig, vòng chờ ready, ánh xạ lỗi, đường model) không còn ở hai crate đó.
3. [core] Recall gate doc locate trên corpus ghim giữ nguyên số (91.7% / 95.8% và 67.0% / 92.0% tại top 3 / 10).
4. [core] File khai báo do `semantic-search` sở hữu có đủ trường của §6 cho ba space; đường dẫn index suy từ id, không người gọi nào truyền đường dẫn.
5. [core] API truy vấn nhận một SpaceId; không có hàm nhiều space.
6. [core] Một cửa vòng đời `status/stop/reset/run --space`; không kèm `--space` liệt kê danh mục; `fgos doc index` đã xoá; một hàng doctor con trỏ cho mọi space; một file changelog.d.
7. [core] `nearest_rows` không đọc profile rules; rows có ngưỡng khai riêng (provisional được).
8. [core] Không thêm daemon, watcher thường trực hay làm ấm; pin pkm không đổi ngoài task space authority.
9. [core] Báo cáo đo recall authority với kết luận giữ hay bỏ p-peokivdmox.
10. [core] Spec cho `semantic-search` (kèm "Lịch sử quyết định" mang SS-D1 đến SS-D9) và spec documentation, ACE cập nhật theo.
11. [debt-ok] Ngưỡng rows đo trên backlog thật thay cho provisional.
12. [debt-ok] Space authority (phụ thuộc pkm có đơn vị theo phần tử list và tìm theo độ mịn unit và đo dương).
13. [debt-ok] Thời gian lần hỏi đầu và câu "mỗi worktree có index riêng không" được đo và ghi vào spec.

## Còn mở cho owner

Không còn câu thiết kế nào mở. Owner cần ghi vào sổ câu hỏi các câu đã trả lời trong chat (danh sách ở hand-off); Q4 (q-ptc7phxteh) chặn `authority declare` và việc đưa plan lên ready.
