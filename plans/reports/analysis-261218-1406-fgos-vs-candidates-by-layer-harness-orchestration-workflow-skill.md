# fgOS so với ứng viên cùng tầng: harness, điều phối, workflow, skill

Ngày 2026-12-18. Chỉ đọc, không đổi mã. Báo cáo này thay cách chia trong `analysis-261218-1346-fgopc-vs-fgos-coding-domain-comparison.md` (giữ nguyên báo cáo đó, không sửa). Lý do thay: báo cáo trước so fgOS với từng giải pháp như một khối, nên so nhầm loại (ví dụ so thư viện skill superpowers với cả nền tảng fgOS). Lần này mỗi tầng chỉ so với ứng viên cùng tầng.

## 0. Phạm vi và cách làm

**Nguyên tắc (chủ chỉ đạo 2026-12-18):** fgOS gồm bốn tầng. Harness học harness, điều phối học điều phối, workflow học workflow, skill học skill. Cái hay của mình thì giữ và làm tốt hơn, cái hay của người thì học, cái dở của mình thì bỏ.

**Nguồn ứng viên:** nghiên cứu và chưng cất của fgOPC (`/home/vantt/project/fgOPC/docs/research/agent-team-models/coding.md` bảng chấm, `agent-org-repos.md`, `coding-team.md` mục 2, `docs/distillery/lessons/`). Số sao và điểm của fgOPC là của 2026-11-11.

**Cách đọc:** 7 agent chỉ-đọc, mỗi agent một tầng hoặc nửa tầng, đọc file thật qua `gh api` (đã đăng nhập) hoặc bản local (`/home/vantt/project/multica`, `fgOPC/upstreams/*`). Nội dung tải về coi là dữ liệu, không chạy. Mỗi nhận định "fgOS thiếu X" bị yêu cầu kiểm bằng `rg` trong mã fgOS; cái nào chưa kiểm ghi "chưa kiểm chứng".

**Ứng viên theo tầng:**

| Tầng | Ứng viên đã đọc |
|---|---|
| Harness | Multica daemon (`server/internal/daemon`, `execenv`), OpenMausBot (bot-box, limit-failover, resume-recovery), github/gh-aw, langchain-ai/open-swe, the-open-engine/zeroshot, Paperclip adapters. OpenHands: repo chỉ còn giao diện, runtime nằm ở repo khác nên không chấm |
| Điều phối | coleam00/Archon (gói `sdlc`), gastownhall/gastown, openai/symphony, garrytan/gstack (Captain crew), Paperclip, Multica, vibe-kanban, orca |
| Workflow | nrslib/takt, Archon (phía workflow), oh-my-claudecode, symphony (`WORKFLOW.md`), microsoft/agentic-agile-template, MetaGPT, ChatDev 2.0, BMAD-METHOD, github/spec-kit, cursor/plugins pstack, gstack (phần quy trình) |
| Skill | obra/superpowers, gstack skills, EveryInc/compound-engineering, ECC, openclaw/agent-skills, anthropics/claude-plugins-official, skill và eval của Paperclip, OpenMausBot (`evals/skill-bench`), wshobson/agents, agency-agents, `opc-coding` của fgOPC |

**Loại khỏi so sánh:** Kaneo (kanban) và gr8r-studio (giao diện mẫu) không có gì thuộc bốn tầng. Báo cáo trước đã so nhầm hai cái này.

**Cần biết ngay:** gói `sdlc` của Archon tự ghi **deprecated** ở đầu `pack.yaml` (thay bằng "Archon software factory", chưa kiểm gói thay thế). fgOPC chấm Archon 15/16 ngày 2026-11-11, trước khi nó bị đánh dấu này. Chỉ học ý tưởng, không bám nguyên mẫu.

**Nhãn:** GIỮ+TỐT HƠN, HỌC, BỎ, KHÔNG NHẬN (kèm nguyên tắc fgOS xung đột), KHÁC-NHAU-CHÍNH-ĐÁNG.

## 1. Bảng điểm theo tầng (tất định / nhanh / rõ ràng, thang 5)

Điểm là phán đoán của agent từ file đã đọc, không đo chạy thật. Mỗi ô là một số, không cộng gộp giữa tầng.

| Tầng | fgOS | Ứng viên (cao đến thấp theo tất định) |
|---|---|---|
| Harness | 4,5 / 3 / 4 | gh-aw 4,5 / 2,5 / 4; OpenMausBot 4 / 4 / 4,5; zeroshot 4 / 4 / 3,5; Paperclip 3 / 3 / 3,5; Multica 2,5 / 4 / 3,5; open-swe 2,5 / 3 / 3 |
| Điều phối | 5 / 3 / 4 | Multica 5 / 4 / 4; gstack 4 / 3 / 5; Symphony 4 / 3 / 5; Paperclip 4 / 3 / 2; Archon sdlc 3 / 4 / 4; vibe-kanban 3 / 4 / 3; Orca 3 / 4 / 3; Gastown 2 / 4 / 3 |
| Workflow | 5 / 3-4 / 4 | gstack 4 / 4 / 3; Archon 4 / 4 / 4; takt 3 / 3 / 4; BMAD 3 / 3 / 4; spec-kit 3 / 4 / 4; pstack 3 / 4 / 3; ChatDev 3 / 2 / 3; MetaGPT 2 / 2 / 3; oh-my-claudecode 2 / 4 / 3; symphony 2 / 3 / 3; microsoft 1 / 3 / 5 |
| Skill | 4-4,5 / 2-3 / 3-4 | OpenMausBot 5 / 4 / 4; gstack 4 / 3 / 3,5; openclaw 4 / 3 / 4; compound-engineering 3 / 3 / 4; Paperclip 3 / 4 / 4; superpowers 1,5 / 3 / 4,5; ECC 2 / 2 / 4; claude-plugins 2 / 2 / 4; opc-coding 2 / 5 / 4; wshobson 1 / 3 / 3; agency-agents 1 / 1 / 2 |

**Đọc bảng.** fgOS dẫn về độ tất định ở cả bốn tầng, và gần như luôn thua về tốc độ. Hai điểm đáng chú ý: Multica ngang fgOS về tất định ở tầng điều phối (máy trạng thái SQL, lease), và OpenMausBot ngang hoặc hơn ở tầng skill (bench đo skill tất định). Ứng viên có điểm rõ ràng cao nhất thường là những bên ít cơ chế nhất (microsoft, superpowers, symphony), còn lại là tài liệu viết gọn.

## 2. Tầng HARNESS

fgOS: `packages/session-host`, `terminal-control`, `execution` (engine, bind, accounts), `process` (containment, sweep), `run-supervisor`, `agent-protocol`, `docs/platform/agent-confinement/spec.md`.

### GIỮ và làm tốt hơn
1. **Phân loại lỗi provider theo hợp đồng giao thức, không theo văn bản lỗi** (`packages/agent-protocol/rust/src/outcome.rs`, `ProviderSignal`; `terminal-outcomes.v1.json`). Multica đối chiếu chuỗi văn bản (`daemon/poisoned.go`), OpenMausBot chỉ có `resetsAt`. Cải thiện: dùng `reset_hint` và `requested_wait_ms` đã parse để đặt hạn quarantine thay cho cooldown cố định 30 phút (`DEFAULT_QUARANTINE_PROBE_COOLDOWN_MS` trong `accounts/state.rs`).
2. **Chứng minh sandbox bằng probe, fail-closed** (`confinement/driver/bwrap.rs`, 9 probe), cộng định danh tiến trình bằng `start_time` (`packages/process/rust/src/facts.rs`, `containment/`). Multica chạy `danger-full-access` có chủ đích trên Linux (`execenv/codex_sandbox.go`); zeroshot tự ghi "provenance, không phải OS sandbox".
3. **Usage "không biết" khác 0, và vòng đời attempt có `adopt`** (`packages/run-result/rust/src/usage/*.rs`, `run-supervisor/spec.md` dòng 248): chết ở điểm nào cũng có chỗ xử lý đã định.
4. **Dọn tiến trình con** (`containment/{linux,windows,pgroup,macos}.rs`, `sweep.rs`) cùng hướng với zeroshot. Cải thiện: thay chữ "best-effort" cho descendant `setsid` (`containment/linux.rs` dòng 371) bằng một probe đo được.

### HỌC
| Điều học | Từ đâu | Cách nhỏ nhất ở fgOS | Ghi chú |
|---|---|---|---|
| **Egress có lọc** | OpenMausBot `docs/bot-box.md` (net namespace chỉ loopback, proxy chặn LAN và metadata); gh-aw `reference/network.md` (allowlist theo domain, mặc định `defaults`) | Hiện thực `filtered` trong driver bwrap. `bwrap.rs` dòng 730-734 hiện từ chối `deny` và `filtered`; schema `networkFilter` trong `policy/shape.rs` đã có | Điểm yếu thật lớn nhất của tầng. Spec §4 nói "không đảm bảo network bị chặn", phải đổi spec cùng đợt |
| **Không xoay account thuê bao cùng engine** | OpenMausBot `server/limit-failover.ts` (vì điều khoản nhà cung cấp) | Cờ khai `account.billing: subscription\|api`, walk của seat-binding bỏ account cùng provider thuê bao khi bị usage-limit | **Cần chủ quyết**: chưa xác minh điều khoản từng provider; `seat-binding/spec.md` dòng 345 ghi rõ có xoay account |
| **Timeout theo tiến triển ngữ nghĩa** | Multica `pkg/agent/agent.go` (`SemanticInactivityTimeout`, `FirstTurnNoProgressTimeout`) | Adapter agent-protocol báo "có tiến triển" thay vì "có byte" | Spinner của CLI làm idle timer không bao giờ chạm. Chưa kiểm adapter hiện nay đã làm một phần chưa (spec dòng 123) |
| **`--resume` không lặp hành động ra ngoài** | OpenMausBot `server/resume-recovery.ts`, `docs/runtime-contract.md` I8 (không chạy lại khi đã push hay post) | Một trường danh sách hành động ngoài trong receipt của attempt | fgOS đã có nửa đầu (`delivery-unknown` thì không gửi lại mù); chưa đọc hết `settlement/pipeline.rs` |
| **`--mutate` cho probe** | OpenMausBot bot-box (gỡ một lớp bảo vệ thì đúng probe tương ứng phải đỏ) | Bỏ một cờ bwrap, probe tương ứng phải đỏ | Bằng chứng probe không rỗng |
| **Parser usage cho `omp`** | Paperclip `usage-checkpoint.ts` (allowlist trường) | Thêm `usage/omp.rs` | Đã kiểm bằng `ls`: có adapter terminal `omp.rs` nhưng không có parser usage `omp` |
| **Cấu trúc adapter "core" và "contributed"** | zeroshot `harnesses/adapters/{core,contributed}/<cli>/{command,permissions,session}.rs` | Thêm CLI mà không nới lõi; tách `permissions` khỏi `command` | Giữ vector hợp đồng của fgOS (`contracts/fixtures/terminal/<cli>/vectors.json`); Multica không có |
| **Chế độ `observe` trước `enforce` cho ngân sách mới** | open-swe `github/sandbox_budget.py`; gh-aw `max-turns`, `max-ai-credits` | Khi có trần chi phí thì đo trước rồi mới chặn | Chưa cần trần tiền khi dùng đăng nhập thuê bao |
| **Bước chuẩn bị có thể treo chạy trong tiến trình con có hạn** | Multica `execenv/isolation.go` | Cho `finalize_home` nếu dùng đĩa chậm | Chưa kiểm chứng từng treo |

### BỎ
1. Cooldown quarantine cố định 30 phút (xem GIỮ 1).
2. Câu "best-effort" cho descendant thoát `setsid`: thay bằng probe đo được.
3. Trạng thái chồng nhau trong `agent-confinement/spec.md`: đầu spec ghi "carriage only; current implementation truth is not certified" trong khi thân spec ghi IMPLEMENTED (RUL11: gom về một câu trạng thái).

### KHÔNG NHẬN / KHÁC-NHAU-CHÍNH-ĐÁNG
- Broker khóa API (OpenMausBot): fgOS dùng đăng nhập thuê bao nên không có key để broker; allowlist tên env của fgOS (`worker-env-allowlist.v1.json`) chặt hơn danh sách xóa của OpenMausBot (`credential-env.ts`). Chỉ đáng làm nếu thêm executor dùng API key.
- Chạy xa (ssh, sandbox thuê): ngoài mission #1 và #2 hiện nay. Nếu mở thì học Paperclip (đồng bộ cwd hai chiều, lỗi sync-back là lỗi run), tránh open-swe (phụ thuộc dịch vụ ngoài).
- Phát hiện "phiên nhiễm độc" của Multica: fgOS chạy mỗi unit là attempt mới nên ít cần (RUL104).
- Mô hình ghi qua job riêng có quyền của gh-aw (`safe-outputs`): cùng hướng với cổng ghi của fgOS, không thêm cơ chế.

### Chưa kiểm chứng (tầng harness)
- OpenHands: runtime, sandbox, event stream nằm ở `OpenHands/software-agent-sdk`, không đọc.
- Cài đặt `egress-gate.ts`, `broker.ts`, `seccomp.ts` của OpenMausBot chỉ đọc qua `docs/bot-box.md`.
- gh-aw chỉ đọc tài liệu, không đọc Go; open-swe chỉ đọc ba file; zeroshot chỉ đọc `execution.md` và vài file.
- Số liệu tốc độ (5 ms, 3 MB của box OpenMausBot) là tự khai trong tài liệu của họ.

## 3. Tầng ĐIỀU PHỐI

fgOS: `packages/supervision` (`keeper.rs`, `wake.rs`, `watcher.rs`), personas (`core/agents/*.yaml`, `head-permissions.v1.json`), admission (`portfolio.rs`, `supervisor.yaml`, `workerSlots.yaml`), claim (`docs/platform/work-state/spec.md`), mailbox, `write-scope`, `resource-referee`, land (`docs/platform/land/spec.md`).

### GIỮ và làm tốt hơn
1. **Claim bền, đa máy, bằng ref tạo-một-lần trên origin** (`refs/fgos/claims/<kind>/<id>`). Symphony giữ claim trong RAM và tự nhận không sống sót qua restart (SPEC §14.3). Multica dùng SQL, cần server.
2. **Bảng quyền biên dịch vào crate** (`head-permissions.v1.json`: kế thừa, tiền tố dài nhất, deny thắng ask thắng allow). Gastown chạy mọi vai bằng cờ bỏ qua quyền; gstack viết luật owner-only bằng chữ.
3. **`keeper::decide` là hàm thuần** cùng sàn RAM và đĩa giữ việc admit (`supervisor.yaml`: `memoryFreeFloorMb`, `diskFreeFloorGb`). Cả ba ứng viên không có sàn tài nguyên đo từ hệ điều hành.
4. **Phát hiện xung đột trước khi chạy** (`write-scope`, `resource-referee`, `land-base-overlap`): ứng viên khác chỉ cô lập thư mục.
5. **Dò kẹt bằng tín hiệu thật** (chữ mới trên màn hình, socket, trạng thái giao thức; không có file heartbeat, `run-supervisor/spec.md` dòng 91). Chắc hơn ping bằng nudge của Gastown, vì cách đó dựa vào việc LLM chịu trả lời.
6. **Gộp wake và chống vòng wake nhiều tầng đã có** (đính chính nhận định trước): trùng theo id, wake chỉ báo sức chứa không đánh thức LLM (`wake.rs`, `CAPACITY_KINDS`), `wakeFailureLimit: 3`, `maxRounds`, `mainCommits.perHourMax: 12`, mailbox `loop.maxPerWindow: 12`/600 giây và `chain.maxDepth: 6`.

### HỌC
| Điều học | Từ đâu | Cách nhỏ nhất ở fgOS | Độ tin cậy |
|---|---|---|---|
| **Claim hết hạn hoặc mồ côi** | Multica lease 45 giây (`055_task_lease_and_retry.up.sql`); Archon `stuck.ts` | Một hàng watcher báo "claim còn nhưng holder không còn head sống quá N phút", để supervisor hoặc secretary quyết, không tự cướp. Spec ghi "No takeover of another machine's claim exists" | **Cao**: hai agent độc lập cùng nêu; `backlog-door.v1.json` không có mã refusal về expire hay takeover |
| **Kẹt = hạn đồng hồ VÀ mất tín hiệu sống** | Multica `cmd/server/runtime_sweeper.go` | Chỉnh `watcher.rs` và `watcher.yaml`; không phạt việc dài mà còn sống | Trung bình |
| **`failure_reason` có phân loại** | Multica migration 055 | Thêm một trường vào event keeper để chỉ retry lỗi hạ tầng, không retry lỗi của agent | Trung bình |
| **Backoff mũ và cooldown cho việc của worker** | Symphony SPEC §8.4 (`min(10s·2^(n-1), 5 phút)`); Gastown `redispatch_cooldown` | Khóa `backoffSec` cạnh `maxRounds`, `decide` trả `Hold("backoff")` tới hạn. Hiện backoff chỉ có cho supervisor (`wake.rs`) | Trung bình; chưa kiểm có chỗ khác chặn |
| **Tăng tier sau N lần hỏng** | Gastown `ModelEscalationRule{promote_after_failures}` | Dùng `rounds` mà keeper đã đếm làm đầu vào bảng tier của seat-binding | Đã `rg promoteAfter\|modelEscalation`, không có |
| **Bisect khi gate đỏ, rebuild tối đa một lần** | gstack merge train (`captain.md`) | Một nhánh trong land door; không dựng hệ thống train. Không học "wave PR" | Thấp-trung bình: chưa đọc mã gstack |
| **Duyệt thường trực** (có ngày, lời, tham chiếu `q-`, hết hạn) | gstack "Approvals three shapes" | Gắn vào plan merge-consent đang nháp (`261218-1049-merge-consent-plan-footprint`); quyền phải sinh từ footprint và class rủi ro máy kiểm được, không từ câu chữ | Cao: cũng nêu ở tầng bảo mật |
| **Cổng cứng thành dữ liệu cấu hình** | Archon `merge_lane`, `protected_paths`; `would_change`, `if_unanswered` trong câu hỏi | Thêm hai trường vào mẫu câu hỏi (`owner-communication.md`); xác nhận `protectedConfigPaths` phủ cả đường land | Trung bình |
| **Mỗi tick đối chiếu lại với thực tế ngoài** | Symphony §8.5 | Xác nhận watcher có dò lead còn sống khi plan đã `done` (chưa kiểm) | Thấp |
| **Ngưỡng kẹt theo vai** | Gastown `[health] stuck_threshold` | Khóa trong `watcher.yaml`; đã `rg stuckThreshold` không thấy | Trung bình |
| **Lead giao việc ngắn rồi dừng** | Multica `squad_briefing.go` | Một dòng trong `core/agents/lead.yaml` | Rẻ nhất để giảm token |
| **Thư hoàn tất mang id attempt và `outcome`** | Orca `send --type worker_done --dispatch-id --outcome` | Mailbox: kết quả khớp đúng lần chạy | Chưa kiểm run-result có đã trùng khớp chưa |
| **Test "đừng gộp wake vào kẻ đã chết"** | Paperclip `heartbeat.ts` `filterZombieCoalesceTarget` | Một ca test cho keeper: `waitingOn` hết hạn, đã gộp, mà người giữ chết | Nhỏ |

### BỎ
1. Các số của mailbox còn ghi "chưa đo trên fgOS" (`core/config-standard/mailbox.yaml`, spec): đo thật một lần rồi chốt, xóa lời ghi chú.
2. Backoff chỉ riêng cho supervisor (`wake.rs`): đưa cùng cơ chế vào keeper để một cửa phục vụ cả supervisor và worker (L10).
3. Các hậu tố "(planned)" cũ trong spec supervision: xóa để một nguồn chân lý.
4. `sessionGoneLimit` và `sessionNoResultLimit` mặc định bằng 0 (tắt): bật khi có số đo. Đây là cấu hình đang bỏ trống, không phải bỏ cơ chế.

### KHÔNG NHẬN
- **Vai điều phối do LLM sống lâu** (Gastown mayor, deacon, witness, refinery): trái "tất định bằng binary" và "chú ý của chủ khan hiếm". Một witness LLM cũng cần witness.
- **Org chart `reportsTo`** (Paperclip): sơ đồ tổ chức là dữ liệu chạy được, trái khai báo và tất định.
- **Tự chạy lại task mồ côi** (Multica `max_attempts`): có thể lặp push hay post, trái đúng và ổn định trước. Giữ `adopt` quyết toán.
- **Mô hình Run/Task/Dispatch của Orca**: đắp thêm cạnh backlog door (L10); chính Orca ghi là thử nghiệm.
- **LLM đọc chính sách viết văn xuôi** (Archon `policy/*.md`): chỉ nhận phần cổng cứng là dữ liệu.
- **Kênh email/SMS để leo thang** (Gastown): owner đọc qua secretary, một cửa.
- **Gộp mẻ merge** (Gastown `refinery/batch.go`): vấn đề thật là 88% commit trên main không phải code (`core/instructions/writes-to-main.md`), cần bớt commit chứ không gộp mẻ.

### Chưa kiểm chứng (tầng điều phối)
- Chưa đọc mã `crew/lib/*.ts` của gstack, `internal/refinery/engineer.go` và `internal/mail/*` của Gastown, `queue.ts` của Archon; chưa kiểm gói thay thế của Archon.
- Watcher có ngưỡng kẹt theo vai không; có dò lead mồ côi khi plan đã done không; land có dừng khi nhánh mặc định đỏ không; span `fgos.supervisor.wake` có ghi số wake đã gộp không; thay đổi trạng thái plan có kích tick ngay hay chờ 60 giây.
- Paperclip, Multica đọc bản local cũ (2026-10-28 và 2026-11-11); vibe-kanban và Orca chỉ đọc vài tài liệu.
- "Không có trần chi phí token" dựa trên `rg` hẹp trong `packages/*/rust/src`, `apps`, `core/config-standard`.

## 4. Tầng WORKFLOW

fgOS: `domains/coding/workflows/*.yaml` (deliver, plan, discover, shape, retro, cleanup), `packages/workflow` (admission rules, guards), `domains/coding/slice-kinds.yaml`, `domains/coding/task-specs/*.md`, `core/skills/_shared/plan-contract.md`, `domains/coding/rust/src/plan`.

### GIỮ và làm tốt hơn
1. **Ranh giới `must:` / `unenforced:` / `should` trong `deliver.yaml`** là rõ nhất trong tất cả bên. ChatDev để mọi cạnh là `condition: 'true'`; BMAD và oh-my-claudecode chỉ là chữ; spec-kit chỉ có cờ `optional`. Cải thiện: mỗi dòng `unenforced` (ví dụ `tasteful-architecture`) có hạn xem xét hoặc điều kiện biến thành guard.
2. **Cổng bằng code gắn vào đối tượng cụ thể**: `verify-receipt` gắn digest cây (`receipt-stale` khi cây đổi), hai receipt riêng cho cây của child và cây tích hợp, `human-consent` gắn digest. Tương đương verdict gắn SHA của pstack, nhưng có máy kiểm.
3. **`independence-blind`** ép cách ly seat review (`packages/workflow/rust/src/admission/rules.rs`). takt và Archon chạy song song nhưng không chứng minh được cách ly.
4. **Hợp đồng plan kiểm bằng máy** (footprint, `base` sha, `[core]` và `[debt-ok]`) chặt hơn schema PRD của MetaGPT. **`slice-kinds.yaml`**: rigor suy từ đường dẫn, lead không tự hạ.
5. **Land là giao dịch tối thiểu, không chạy lệnh nào** (`docs/platform/land/spec.md`); verify tách riêng trước đó. Chạy lại một lần cho test đỏ đã có (`domains/coding/rust/tests/test_run.rs:375`), giống gstack; còn thiếu sổ ghi case chập chờn để `fgos friction` đếm.
6. **Việc phát hiện thêm ngoài phạm vi** đã có cấu trúc (`discoveredFrom`), hơn "workpad" của symphony.

### HỌC
| Điều học | Từ đâu | Cách nhỏ nhất ở fgOS | Độ tin cậy |
|---|---|---|---|
| **Bước phân xử finding của review** (xác minh từng phát hiện với code thật, bỏ mức độ do lens tự gán, cấm bác chỉ vì "giống cái đã bác", route `patch`/`decision_needed`/`defer`) | BMAD `skills/method/bmad-code-review/step-03-triage.md`, `step-04-route.md`; takt `review-adjudication.md`; Archon `disposition` | Bảng finding trong output của `review-item` (id, verdict, bằng chứng một câu, route). `review-item.md` hiện chỉ có `APPROVED`/`REJECT`; `rg adjudicat` trong `domains/coding` và `packages` không ra gì | **Cao nhất**: ba agent độc lập cùng nêu, được xếp ưu tiên cao nhất |
| **`disposition` cho mỗi finding** (sửa, bác kèm bằng chứng, ngoài phạm vi) và review sau chấm lại mọi lần bác | Archon `archon-deliver.yaml` | Field trong output của `fix-verify-red` và `implement-item` | Cao |
| **`origin` của lỗi đỏ** (introduced, inherited, environment, incomplete) | microsoft luật 4; Archon `red_cause` | Enum trong receipt của `verify`; khớp luật DoD "trunk red có chủ": đỏ inherited không chặn plan, đỏ introduced thì chặn | Cao |
| **Khai báo vòng lặp trong workflow** (`cycle`, `maxRounds`, `onExhausted`) | takt `loop_monitors` ngưỡng 3; Archon `max_iterations: 4`; oh-my-claudecode `max_fix_loops: 3`; ChatDev `loop_counter` | Hiện chỉ có ngân sách khung (`fallbackPerSeat`, `deviationsBeforeAsk`); `deliver.yaml` không có số vòng fix hay review. Hết vòng thì admission hỏi owner theo mẫu 5 phần, không dừng im lặng | Cao |
| **Phát hiện vòng lặp không tiến, tiêu chí tất định** | takt `loop_monitors.judge` | Hai vòng liền có cùng nguyên nhân đỏ và digest cây không đổi thì dừng; không thêm persona | Trung bình |
| **Điều kiện hội tụ** | gstack (`review_cap_mode=convergence`) | Vòng review thứ 3 trở đi chỉ chạy khi số finding duy nhất giảm; cắm vào `fix-verify-red` | Trung bình |
| **`claims-check` và `deletion-check`** | BMAD `references/claims-check.md`, `deletion-check.md` | Hai lens trong `fgos-coding-validating`; không thấy tương đương trong fgOS | Cao; lens xóa khớp L10 |
| **Kiểm độ phủ yêu cầu sang phase** (mỗi tiêu chí `[core]` có ít nhất một phase hoặc test chứa nó) | spec-kit `templates/commands/analyze.md` | Làm bằng máy trong `plan-contract-check`, không dùng LLM | Cao |
| **Postmortem khi land bị revert** ("vì sao mọi reviewer đều tin thay đổi là đúng") | gstack `captain.md` lessons loop | Một trigger trong `retro.yaml`; `rg postmortem` ở `domains/coding` không ra | Cao |
| **Dòng `Unverified:` bắt buộc** trong báo cáo đóng của lead | gstack READY contract | Cạnh `## Named debt` | Nhỏ |
| **Quy tắc rework** (quay lại từ `approved` bị từ chối thì chạy lại `review-item` với thread chưa giải quyết) | symphony `WORKFLOW.md`; Archon `threads.json` | Không thêm trạng thái trên backlog (L10) | Trung bình |
| **Triage tại cửa vào**: dừng không ghi gì khi cấu hình thiếu, chống trùng trước khi mở row | pstack `triage-issue-reports` | Chưa kiểm `fgos backlog add` chống trùng ở mức nào | Thấp |
| **Hai kind đo mới**: `rounds-to-clean`, `recurring-class-share` | microsoft `evaluation-framework.md` (không nhận khung 8 chiều) | Trong cửa `fgos metrics` hiện có | Chưa kiểm chứng kind đã có chưa |
| **TDD đỏ-trước cho từng tiêu chí** | fgOPC Minh (superpowers) | Một dòng trong `plan-contract.md` §3, máy kiểm bằng `fgos coding test run --base`; không thêm skill | Đã tìm `tdd` trong `domains/coding/skills`, không ra |
| **QA không đọc mã** | fgOPC Vy; openclaw `behavior-validator` | Task-spec gắn `independence-blind` có sẵn, chỉ bật cho slice rigor cao | Tính năng mới, cần chủ chọn |
| **Tầng model nhỏ để chọn lens review** | Archon `route` | Chưa kiểm `seats.v1.json` có sẵn tầng `small` chưa | Chưa kiểm chứng |

### BỎ (hoặc thay)
1. **Verdict review chỉ có hai giá trị** (`APPROVED`/`REJECT`, `review-item.md`): thay bằng bảng finding có `severity`, `disposition`, `origin`.
2. **`fix-verify-red` không có trần vòng tường minh**: thay bằng khai báo vòng và điều kiện hội tụ ở trên. Nó cũng sửa từng lỗi đỏ, không nhóm theo lớp nguyên nhân (microsoft luật 1-3): thêm mục nhóm lớp vào task-spec, chỉ là văn bản.
3. **`scripts/plan-contract-check.mjs` (Node) song song với `domains/coding/rust/src/plan/rules.rs`**: hai bản cho cùng một luật, trái L10. Plan `261217-2108-plan-contract-one-coding-verb` đã thay.
4. **Phần pre-land bằng chữ trong `domains/coding/AGENTS.md`**: gánh toàn bộ bằng chứng trước land trong khi land không chạy lệnh nào. Thay bằng guard máy đọc bằng chứng verify khớp cây (plan `261218-1217-iron-law-refusal-from-facts` đang theo hướng này).
5. **Workflow `coding/cleanup`** chỉ có một bước `operation: none` khi `fgos worktree remove --delivered-to` đã làm: đề xuất gộp vào closing của `deliver` (chưa kiểm ai gọi).
6. **`unenforced: tasteful-architecture`** nên chuyển vào bảng finding khi đã có `severity`; bằng chứng yếu hơn các mục trên.

### KHÔNG NHẬN
- **Pub-sub `_watch` của MetaGPT**: thứ tự do tin nhắn quyết, khó tất định; giữ milestone tường minh.
- **Cảnh báo không cưỡng chế** (microsoft `review-cycle-warning.yml` luôn pass): ngược "tất định". Vấn đề đó giải bằng khai báo vòng ở admission.
- **"Workpad" một comment của symphony**: fgOS đã có event store, tiến độ một nơi.
- **Cột kanban với handler tự gán** (Multica, Kaneo): bước tiếp theo suy từ milestone và bằng chứng.
- **Mô hình persona dày** (BMAD analyst/pm/po): fgOPC cũng đã loại.
- **Framework đánh giá 8 chiều** (microsoft): to hơn nhu cầu (RUL104).

### Chưa kiểm chứng (tầng workflow)
- Skill `fgos-lead` có thể đã đếm vòng bằng chữ; agent không đọc file đó. "Không có số vòng trong YAML" chỉ chắc cho `deliver.yaml` và `plan.yaml`.
- Chưa đọc `packages/workflow/rust/src/runtime.rs` và `gate.rs` (nơi cưỡng chế `fallbackPerSeat` lúc chạy).
- Chưa đọc `land.rs` để xác nhận land không đòi bằng chứng verify; `deliver.yaml` còn nhắc "post-merge verify" ở cửa approve, có thể có hai đường song song.
- Có guard ép người chấm khác người viết (và khác họ model) hay không: chưa kiểm.
- gstack chỉ đọc `captain.md` và `READY.md`: chưa biết guard READY là mã hay chữ. symphony cũ nhất (lần đẩy gần nhất 2026-09-15). MetaGPT lần đẩy gần nhất 2026-01-21.
- Chưa đọc `fgos-coding-validating/SKILL.md` đầy đủ nên chưa biết nó đã có phân xử ngầm hay chưa.

## 5. Tầng SKILL

fgOS: `core/skills/*` (17 skill), `domains/coding/skills/fgos-coding-*`, `core/skills/_shared/*.md`, `core/instructions/*.md` (33 file), `core/agents/*.yaml`, `fgos-coach`, `instruction-audit`, `packages/agent-context-engine`.

Điểm cốt lõi về superpowers (so đúng tầng): sức mạnh nằm ở **văn phong ép buộc** (Iron Law một câu, bảng Excuse/Reality, Red Flags) nhưng **không có kiểm tra cơ học đứng sau** (tất định 1,5/5). Học kỹ thuật viết, không chép skill.

### GIỮ và làm tốt hơn
1. **`instruction-audit` và `plan-contract-check`**: không ứng viên nào có tương đương (đã tìm trong cả bốn repo của nhóm A).
2. **Hợp đồng worker `[DONE]`/`[BLOCKED]`**, worker không commit, driver chạy lại verify (`core/skills/_shared/coding-worker-contract.md`): cưỡng chế bằng cơ chế; superpowers chỉ nhắc "đừng tin báo cáo thành công".
3. **Closing gate so với baseline tại branch point** (D-ADR0086, `core/instructions/ready-plan-runs-unattended.md`): không ứng viên nào có.
4. **Ma trận khả thi của `fgos-coding-validating`**: mỗi dòng cần artefact thật, cấm "should work", ghi defect theo lớp qua `fgos metrics record`. Cải thiện: mở rộng cùng luật sang finding của review thay vì thêm lượt xác minh.
5. **Vòng học `fgos-coach` kèm `rule-evidence`**: có trần (`coach.maxSignatures`, `maxProposals`), không sửa luật tại chỗ, đề xuất xóa luật không ai trích dẫn. Cải thiện: gắn ngưỡng lặp cụ thể (ví dụ ba lần trong `friction rank`) làm điều kiện tự đề xuất.
6. **Golden byte-for-byte của đầu vào mở phiên** (`packages/agent-start-context/goldens`) và `decision_boundary` khai báo trong `core/agents/*.yaml`. Cải thiện: thêm trường `must_not` tường minh, kiểm bằng lint lúc build.
7. **Disposition của finding là dữ liệu ghi được** (`driver-discipline.md`: accepted/rejected/deferred, accepted phải recheck độc lập): superpowers `receiving-code-review` chỉ ép văn phong.
8. **ACE và `bind()`**: kho luật có kiểm trùng và xung đột, chọn model bằng code (hook chặn gọi Agent không qua `fgos dispatch decide`).
9. **Ghi bài học bằng cách grow vào unit sẵn có** (`fgos-coding-knowledge`, `write-door.md`), hơn compound-engineering ở khâu ghi.

### HỌC
| Điều học | Từ đâu | Cách nhỏ nhất ở fgOS | Độ tin cậy |
|---|---|---|---|
| **`gate-integrity`**: phát hiện test bị xóa hoặc skip (RH-1), mock trình bày như bằng chứng thật (RH-2), snapshot sinh lại không có test chủ (RH-3) | gstack `review/gate-integrity.md`; bản chuyển thể fgOPC `opc-coding/skills/gate-integrity` (bảng pattern kèm lệnh `rg`) | Một verb đọc diff trong `fgos coding` (tương đương `gstack-gate-diff`), đưa vào `fgos release check` như cờ "cần người đọc", không tự chặn. Hiện chỉ có câu "never weaken it" (`fgos-coding-implement/SKILL.md:112`) | **Rất cao**: ba agent độc lập cùng nêu (workflow B, skill A, skill B); chưa tìm thấy detector tương đương trong `packages/` (`rg` không thuyết phục) |
| **Lọc finding theo bằng chứng**: HIGH và CRITICAL phải có snippet, kịch bản lỗi, lý do guard hiện có không bắt; "0 finding là hợp lệ" | ECC `agents/code-reviewer.md`; claude-plugins `code-review` ("không chắc thì không báo") | Vào prompt reviewer ở `instruction-audit/references/lane-prompts.md` và panel; bỏ danh sách dương tính giả riêng của JS | Cao |
| **Bảng bác bỏ lý do ngụy biện và quy tắc "sửa hỏng 3 lần thì dừng, nghi kiến trúc"** | superpowers `test-driven-development` (11 dòng Excuse/Reality), `systematic-debugging` | Cột "Reality" vào Red flags của `fgos-coding-implement` và `fgos-coding-validating`, chỉ cho những lỗi đã có friction record. Quy tắc 3 lần đếm cơ học bằng event; mở rộng `fix-verify-red.md` | Cao |
| **"Chưa xong thì không sạch"**: `status: blocked` hoặc thiếu `evidenceRefs` thì không bao giờ thành APPROVED | openclaw `autoreview` | Một mệnh đề vào schema kết quả của `review-item.md` | Cao |
| **Thang P0 đến P3**, mặc định chỉ P0 và P1 chặn merge | openclaw `autoreview`; `opc-coding/agents/quan/RULES.md` | Trường `severity` trong finding | Cao |
| **Lesson đổi thành test hoặc lint trước, tài liệu sau; planner đọc bài học trước khi lập plan** | compound-engineering `ce-compound`, `learnings-researcher.md` | Một dòng "chạy `fgos doc locate` theo chủ đề" vào `fgos-coding-planning` (chưa có bước đọc learning) | Trung bình |
| **Tách review thành hai câu hỏi** (đúng spec; chất lượng), model theo vai, nâng bậc ở vòng sửa thứ 4 | superpowers `subagent-driven-development` | Ghi vào `fgos-lead` | Trung bình |
| **Tám vùng phủ cho tiêu chí chấp nhận** (đường chính, rỗng, biên, lỗi, đồng thời, hiệu năng, tương thích ngược, telemetry; mục không áp dụng ghi "N/A: lý do") | Paperclip `qa-acceptance` | Checklist ở bước viết tiêu chí của `fgos-coding-planning` | Trung bình |
| **Bench skill tất định, có và không có skill** (trung bình, độ lệch chuẩn, ước lượng token; provider scripted không gọi API) | OpenMausBot `evals/skill-bench`, `evals/scorers/skill-bench.ts` | 2-3 skill gây friction nhiều nhất, chọn bằng `fgos friction rank`. Hiện `test/skills/*.test.mjs` chỉ ghim câu chữ | **Cần chủ chọn** (tính năng mới); khoảng trống lớn nhất của tầng |
| **QA mù mã nguồn có phép thử chống gian lận** | openclaw `behavior-validator`; fgOPC Vy | Xem tầng workflow | **Cần chủ chọn** |
| **Học nhỏ**: "đừng chạy lại review cho verdict đẹp hơn"; kiểm HEAD đúng base sau khi tạo worktree; reviewer đòi tính năng thì grep xem có ai gọi không (RUL104); handoff thực thi không được reset về dạng đề xuất | autoreview; superpowers `using-git-worktrees`, `receiving-code-review`; openclaw `handoff` | Mỗi cái một dòng vào skill hoặc instruction đã có | Thấp-trung bình |
| **Tự chấm khi thêm domain mới bằng checklist 15 tiêu chí** | fgOPC `multica/spec/team-design-checklist.md` | Không thêm cơ chế | Thấp |
| **Tách phần đổi theo lượt khỏi brief để giữ prompt cache** | Multica `daemon/prompt.go` (`perTurnContextBlocks`) | Rà `compose.rs` của agent-start-context | Chưa kiểm chứng đã làm chưa |
| **Trần byte cho phần luôn nạp, chỉ giảm** | gstack `test/context-budget-ratchet.test.ts`; fgOPC tiêu chí 15 | Một test; hiện `AGENTS.md` là **42.751 byte** (23 unit sinh ra), OpenMausBot chỉ 1,3 KB; `instruction-audit` chỉ báo, không chặn | Cao (đã grep, không thấy ngưỡng chặn) |

### BỎ
1. **Iron Law dựa trên cờ do caller tự gõ** (`--acknowledge-iron-law`): lần từ chối chỉ in stderr; tài liệu fgOS tự ghi mối nguy "fabricating the transcript". Plan nháp `261218-1217-iron-law-refusal-from-facts` đã nêu hướng bỏ, chờ `q-wb6tznw64v`.
2. **Skill quá lớn nạp mỗi lượt**: `fgos-supervisor` 27,9 KB, `fgos-lead` 19 KB, `fgos-secretary` 17,4 KB, `fgos-coding-planning` 16 KB. Chuyển chi tiết xuống `references/` như `fgos-coding-validating` đã làm, và thêm kiểm trần byte ở pre-commit (hiện `build-skill-wrappers.mjs` không giới hạn byte).
3. **Các unit luôn nạp quá dài**: `ready-plan-runs-unattended` 7,6 KB, `dispatch-decide-door` 4,4 KB, `capability-routing-rules` 3,4 KB. Thay bằng tóm tắt kèm tham chiếu theo nhu cầu (luật L8).
4. **Khối "Impact-analysis capability gate" có thể bị nạp hai lần** vào `AGENTS.md` (chưa chạy `instruction-audit` để xác nhận).
5. **Kiểm skill bằng so khớp câu chữ** (`test/skills/fgos-clarifying.test.mjs` đọc SKILL.md rồi so câu): chữ đổi mà hành vi không đổi thì test gãy, trái "một proof cho một hành vi".
6. **Câu "vi phạm chữ là vi phạm tinh thần"** cuối `fgos-coding-implement/SKILL.md`: bản sao cảm tính từ superpowers, không đi kèm bảng bác bỏ. Hoặc thêm bảng, hoặc xóa.
7. **Đoạn lịch sử thí nghiệm nhúng trong `coding-worker-contract.md`** (khối "Live proof-test finding (tsk-47r)" và "(tsk-1jt, tsk-1dsr) superseded"): chuyển sang `docs/history/`, để con trỏ; worker nạp file này mỗi lần.
8. **12 file prompt-template `architecture-advisory-panel-v1-*`**: gom thành một template tham số nếu ít dùng (chưa có số liệu tần suất).

### KHÔNG NHẬN
- **`verification-loop` của ECC** (chạy lại mọi tầng cho mỗi diff): trái "một bằng chứng cho mỗi hành vi" và "full suite chỉ ở release".
- **Cổng cứng "chưa duyệt thiết kế thì chưa viết code"** của superpowers brainstorming: chặn đứng chờ người, trái "release con người". fgOS hạ câu hỏi vào kho và các mảnh khác vẫn tiến.
- **Phóng 4 cộng N subagent cho mỗi review** (claude-plugins `code-review`): trái token scarcity và luật inline là mặc định.
- **Persona dài nhập vai** (agency-agents Reality Checker 10,9 KB): trái RUL104. Chỉ giữ ý "mặc định kết luận là chưa đạt khi thiếu bằng chứng", fgOS đã có trong validating.
- **Bảng revision và authorization cho instruction** (Paperclip `agent-instruction-revisions.ts`) và **file SOUL** (OpenMausBot-teams, fgOPC): git đã là lịch sử, persona 3 dòng đã đủ (L10, RUL104).
- **Eval promptfoo của Paperclip**: cần khóa API và gọi model thật, trái "tất định bằng binary"; chỉ nhận cách làm golden theo ca thật.
- **Gói skill nhiều workspace** (Multica `skillbundle`, Paperclip `skill-sources.ts`): khác bài toán (fgOS phát hành binary cố định).

### Chưa kiểm chứng (tầng skill)
- Không đo token hay số bước thật; điểm "nhanh" ước từ số dòng và kích thước.
- gstack: chưa đọc `bin/gstack-gate-diff`, nên hành vi detector chỉ suy từ mô tả; chưa chắc "ECC" trong nghiên cứu fgOPC là repo `affaan-m/everything-claude-code` (agent chọn vì khớp tên file `code-reviewer.md`, `verification-loop`).
- `self-improving-agent` (luật "lặp 3 lần thì lên luật"): chỉ thấy qua tóm tắt trong `coding-team.md` dòng 64, không thấy trong cây `openclaw/agent-skills` nên chưa kiểm chứng.
- Chưa đọc `feature-dev`, các lệnh `team-*` của wshobson, `github-pr-workflow` và `task-planning` của Paperclip.
- Các mệnh đề "fgOS thiếu" (bảng bác bỏ, skill debug, detector test bị skip, bước planner đọc learning) dựa trên `rg` ở `core/`, `domains/`, `packages/`; chưa quét hết `apps/`, `docs/platform/`, `plans/`, nên chưa loại trừ khả năng một đề xuất tương tự đang nằm trong plan nào.
- Con số 15 trong 33 luật `core/instructions` là chữ thuần (báo cáo trước) là phân loại thủ công, chưa chạy `instruction-audit`.

## 6. Điểm hội tụ giữa nhiều agent (độ tin cậy cao nhất)

| Điều | Nêu bởi | Tầng |
|---|---|---|
| Phát hiện làm yếu cổng (`gate-integrity`) | workflow B, skill A, skill B, và báo cáo trước | Skill, workflow |
| Phân xử finding review, `disposition`, `origin` | workflow A, workflow B, skill B | Workflow |
| Khai báo trần vòng lặp trong workflow | workflow A, workflow B, skill A | Workflow |
| Claim không hết hạn, không có takeover | điều phối A, điều phối B, và báo cáo trước | Điều phối |
| Duyệt thường trực, gắn với plan merge-consent | điều phối B, bảo mật (báo cáo trước) | Điều phối, bảo mật |
| Bỏ Iron Law dựa trên cờ tự gõ | skill A, bảo mật (báo cáo trước) | Skill |
| Instruction và skill quá dài nạp mỗi lượt | skill A, skill B, instruction (báo cáo trước) | Skill |
| Trần chi phí hoặc ngân sách (cần chủ chọn) | harness, điều phối B | Harness, điều phối |
| Egress có lọc cho sandbox | harness; báo cáo trước | Harness |

## 7. So với báo cáo trước (`analysis-261218-1346-...`)

- Giữ nguyên báo cáo đó. Phần nhận định về wake (gộp, chống vòng) đã đính chính ở đó và được xác nhận lại ở đây.
- Thay đổi: superpowers chuyển sang tầng skill; Kaneo và gr8r-studio bị loại; Archon sdlc bị đánh dấu deprecated; thêm ứng viên chưa có trước đây (gastown, symphony, takt, BMAD, spec-kit, pstack, MetaGPT, ChatDev, openclaw, zeroshot, open-swe, gh-aw, vibe-kanban, orca).
- Hướng chung không đổi: fgOS dẫn về tất định, chậm về tốc độ. Điểm mới là phần HỌC giờ có nguồn cụ thể và thứ tự ưu tiên theo mức hội tụ ở mục 6.
- Phần cắt "BỎ" mới thêm: skill quá lớn có tên và số byte, kiểm skill bằng so khớp câu chữ, đoạn lịch sử trong `coding-worker-contract.md`, backoff riêng cho supervisor, `scripts/plan-contract-check.mjs`.

## 8. Câu hỏi còn mở cho chủ

1. **Xoay account thuê bao cùng provider** (tầng harness): đúng điều khoản không? `seat-binding/spec.md` dòng 345 ghi fgOS có xoay account trong một pool. Chưa xác minh điều khoản từng provider.
2. **Trần chi phí token hoặc ngân sách** (harness, điều phối): có đáng làm khi fgOS chạy trên gói thuê bao CLI? Nếu làm, theo cách `observe` trước `enforce` và ghi qua `fgos metrics record`.
3. **Bench skill tất định** và **QA mù mã nguồn**: hai tính năng mới, cần chủ chọn theo RUL104.
4. Mở row cho nhóm HỌC có độ tin cậy cao (`gate-integrity`, phân xử finding, khai báo vòng lặp, claim hết hạn): cần kiểm trùng `plans/backlog.md` trước. Chưa tạo row nào.
5. Rút gọn skill và instruction lớn (mục 5 BỎ 2 và 3): làm theo plan riêng hay gộp vào việc nào đang có.
