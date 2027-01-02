# Spec: Workflow (guide, case, admission)

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Preserve the Workflow contract, rules, decisions and implementation pointers
Design status: Accepted at atomic cutover
Owner: Workflow component
Source: docs/specs/workflow.md at 947dc310396071a4d530216d5c06d05993d63bf5
Implementation: Native in Rust (`packages/workflow/rust`, D-ADR0092); only the definition kernel trio stays in Node; sizes in section 9 were measured on 2026-12-15 after T6 closed (phase 3k of harden-next-round); the coding cutover (`wf-coding-cutover`) is not done
Provenance: docs/specs/workflow.md at 947dc310396071a4d530216d5c06d05993d63bf5; first committed in 9ec72efbc (2026-10-19)
Writer type: Human + agent coauthor
Canonical for: The Workflow contract: guide, case and admission, with its rules, decisions and implementation pointers
Use this when: Changing how a workflow guide is admitted or how a case runs, or reading the workflow decisions
Do not use this for: Claims that every settled rule is implemented; consult the implementation pointers and tests
Last reviewed: 2026-12-15
Related:
- docs/platform/component-boundary.md
- docs/platform/work-state/contracts/knowledge-registry.md
```

Legacy source metadata (provenance only; not implementation coverage or promotion):

```yaml
---
area: workflow
updated: 2026-10-20
status: settled — owner duyệt 2026-10-19 12:32 (quyết định ở mục 17)
sources: [agent-workflow-model-owner-direction, workflow-design-intent-and-current-state, agent-workflow-model-council-settled, agent-workflow-model-council-reopen, agent-workflow-model-focused-round, agent-workflow-model-independent-review]
decisions: []
coverage: partial
---
```

> **Trạng thái: Settled — owner duyệt spec 2026-10-19 12:32 ("duyệt spec"), quyết định D-ADR0070 (workflow guide + admission ledger; lane AGENT-WF).** Luật mang id `RUL-WF-n` của khu vực này. Các quyết định owner đã trả lời riêng lẻ trước đó được đánh dấu **owner 2026-10-19** (mục 17). D-ADR0070 (workflow guide + admission ledger) supersede một phần 0048 §2 và 0049 §4 của [runner decisions](../runner/decisions/h-36d872fbb0e5.md); 0048 §3 và 0049 §1–3 giữ nguyên. Spec khoá hành vi. **Đã cài trên main** bởi plan [workflow-case-ledger-and-admission](../../../plans/261019-1238-workflow-case-ledger-and-admission/plan.md) (lane AGENT-WF; các merge `78b0921d2`, `c3f2567ab`, `b2017d58b`, `f5974213d`, 2026-10-19 đến 10-20): lõi F1–F7, F9, F11, F12; F13 và coding cutover (R2) chưa làm, ghi ở backlog. Hai chỗ cài khác chữ spec: `--activity` bắt buộc đi kèm `--case`; phép kiểm chéo writer id → attempt chưa xây, cửa kiểm reservation và case còn sống thay vào (mục 6, giao thức ngữ cảnh authority, bước 4). Mục 5.1 mô tả code trước cutover. Owner đã chọn ý tưởng tính năng 2026-10-19 12:35 ("đồng ý, chọn theo đề xuất"): F1–F7, F9, F11, F12 là lõi của cutover; F13 sau khi lõi land; F8, F14, F15, F16 hoãn; F10 không thuộc cutover này (mục 15).

Nguồn: hướng owner (brief-261018-2235); nghiên cứu bước 1 (research-261018-2239); gói hội đồng đã settle (`unit-run-1792368757620-6e4020ea`); gói reopen trả lời Q1–Q6 (`unit-run-1792374387809-85a2ae93`); review độc lập (review-261019-0930); vòng hội đồng tập trung vào phần Rust, đặt tên và cách mang ngữ cảnh case (`unit-run-1792383001628-8dbde4b4`, producer/2 cùng reviewer và red-team của nó); các câu trả lời của owner ngày 2026-10-19 lúc 08:46 và 12:20.

## 1. Mục đích và phạm vi

fgOS chạy nhiều domain (coding hôm nay; marketing, sản xuất video sau này), mỗi domain một kiểu kế hoạch. Owner muốn **agent** thông minh, linh hoạt theo tình huống trước mặt, còn **workflow** trở về đúng ý ban đầu: "một communication guide, một sơ đồ, hướng dẫn tác nghiệp cho một mảng business". Workflow dẫn đường và đặt ràng buộc; nó không phải kịch bản.

Hôm nay ngược lại: một Workflow là DAG các step mà Workflow runner thi hành như "sequencer duy nhất" (0049 §4), nên agent cứng. Quyết định 0049 đóng một lỗ hổng **authority** (ba sequencer chồng nhau), chưa bao giờ cân nhắc độ linh hoạt của agent. Spec này giữ phần authority đó và trả quyền chọn thứ tự về cho agent.

| Phần | Nội dung | Ai mang |
|---|---|---|
| (a) Hướng dẫn tác nghiệp | vai, mốc (milestone), sản phẩm trung gian, khi nào hỏi người, thế nào là xong | Workflow guide |
| (b) Ràng buộc | MUST, SHOULD có lý do, MAY instead | guide + khung được duyệt + guard nền tảng |
| (c) Thứ tự chạy | cái gì trước, cái gì song song | agent đề xuất từng lựa chọn; harness kiểm (c) theo (b) lúc admission và lần nữa tại điểm gây hiệu ứng |

**Workflow hiện tại đã đủ chưa?** Chưa, nhưng không xa. Đã có và giữ: bản ghi run có snapshot guide, event append-only và projection, khoá `advance` theo run, cổng consent đậu theo step, start/resume tách rời, ghế blind, kiểm write-chain cho wave, receipt verify của Unit, hai cửa. Còn thiếu: admission theo ledger, khung được duyệt với hạn mức cộng dồn, milestone gắn subject, sự kiện route/deviation, ràng buộc worktree để một case có ràng buộc không bị "lột" bằng một lời gọi đứng ngoài, và một ledger bền thật (hôm nay không fsync, bộ đọc bỏ qua dòng hỏng). Phải bỏ: dịch máy `--plan`, các trường runner chết trong `feature.yaml`, luật "một Unit hỏng thì cả run hỏng" ở mức case.

**Vì sao "không DSL" khi YAML đã là một DSL?** YAML là một *schema dữ liệu*. Cái bị từ chối là một DSL *tính toán* thứ hai bên trong nó: biểu thức sentry/predicate kiểu CMMN `when: <expr>` do engine diễn giải. Mỗi luật một guide khai là một dòng **gọi tên một kiểm tra đã có** (RUL-WF-7).

### 1.1 Spec này khoá gì, không khoá gì

| Khoá (hành vi, hợp đồng) | Không khoá |
|---|---|
| actor và phép tách authority (mục 3); thực thể và tên id (mục 4); từ vựng (mục 2) | bố cục trường YAML, tên file, tên module, nơi đặt module, khoá cấu hình |
| từ vựng quyết định MUST / SHOULD / MAY instead / unlisted / listed-routes-only | cách đánh vần flag CLI |
| hiệu lực bằng chứng (subject, digest) và L9 | số sáu của catalog như một con số vĩnh viễn |
| catalog MUST đóng cộng mục "unenforced" | ngôn ngữ cài admission (Node hay Rust) |
| N1 và giao thức ngữ cảnh authority (RUL-WF-11), bản ghi ràng buộc worktree (RUL-WF-27) | định dạng nội bộ của Store; tên và rank của hàng khoá |
| AdmissionPort do Execution Core sở hữu, Workflow cài (mục 5.2) | chữ ký cụ thể của port |
| đơn vị đếm của khung và trần seat launch giao cho Unit (RUL-WF-12) | auto-advance như một runtime thứ hai |
| `advance` theo Shape C (mục 5.4) | |
| Work là lớp surface (view, projection) giữa người và engine; Workflow cùng Execution là engine; hai bên nối bằng một contract hoặc adapter, phụ thuộc đi từ Work xuống engine (D-ADR0076 (Work is the surface)) | |
| ledger JSONL được làm cứng tại chỗ (RUL-WF-24) | các phase cài đặt, Size 0/Size 1 như kiến trúc |
| đích supersede một phần: 0048 §2, 0049 §4 (mục 17) | đổi tên file (một bước L10 sau, đề xuất riêng) |
| ranh giới component diễn đạt bằng lời theo manifest (mục 5) | |
| các ví dụ mục 10 như ví dụ khái niệm | |

### 1.2 Bảng tra câu hỏi và quyết định của owner

| Owner hỏi / quyết | Ở đâu |
|---|---|
| 08:46 "đồng ý N1" | RUL-WF-11, mục 17 |
| 08:46 "không mời thêm" | mục 13 (lo ngại giữ thành R1, R3) |
| 08:46 "thêm mục ví dụ vào spec" | mục 10 |
| 08:46 "component boundary/authority" | mục 5 |
| 08:46 "tên runner.mjs anh không nghĩ workflow trong đó" | mục 2.1 |
| 08:46 "tác động tới `fgos run`" | mục 8 |
| 08:46 "có nên chuyển rust không" | mục 5.6 |
| 08:35 "đủ chưa, rework bao lớn" | mục 1, mục 9 |
| 12:20 "ok": N17 = Shape C | mục 5.4, RUL-WF-10, mục 7.4 |
| 12:20 "ok": tên "Playbook proposer" | mục 2.1 |
| 12:20 "ok": ghi file lồng từ worker bị giam thì từ chối, không relay | RUL-WF-11 |
| 12:20 "ok": N1 chỉ ràng hai cửa; ghi trong phiên nằm ngoài ledger; hook là ý tưởng tính năng | mục 1.3, F15 |
| 12:20 "ok": Store (F10) không thuộc cutover này; JSONL làm cứng tại chỗ | mục 5.5, RUL-WF-24 |
| "nhớ ghi nhận các note khi nào thay đổi" | mục 14 |

### 1.3 Giới hạn trung thực của N1 (owner 2026-10-19 đã chấp nhận)

N1 ràng **hai cửa thi hành** (`fgos run`, `fgos workflow start`). Nó **không** ràng lời gọi Edit/Write/Agent trong phiên của một agent tương tác: những ghi đó nằm ngoài ledger của case, chỉ còn approve door giữ ở lúc landing. Bằng chứng mở đầu của spec (chuỗi lead 6.4 bỏ qua luật văn xuôi) phần lớn là loại ghi trong phiên, nên **N1 không đóng sự cố đó**. Phương án đóng sau là một hook trước công cụ đọc bản ghi ràng buộc worktree (F15, mục 15), chỉ có ở Claude Code; không cài trong spec này. Cũng vậy: khung chỉ đếm dispatch đã được admit; một `fgos run` chỉ-đọc không gọi tên case thì không chặn được theo cấu trúc; một lời gọi vừa lột ngữ cảnh vừa nhắm worktree chưa từng bị ràng thì nằm ngoài tầm nhìn của ràng buộc (giam bwrap có thể vẫn chặn ghi).

## 2. Từ vựng

### 2.1 Tên các phần (N13 — owner 2026-10-19 chọn "Playbook proposer")

> **Thuật ngữ đổi theo D-ADR0073 (owner 2026-10-24):** "guide" trong spec này nay gọi là **workflow** (file định nghĩa); **case** giữ nguyên; danh từ **run** chỉ còn nghĩa một ghế chạy một lần. Bảng dưới giữ chữ cũ tới khi văn bản spec được chuyển cùng đợt nhập spec "mức độ áp pattern"; khi đọc, thay "guide" bằng "workflow".

"Runner" hôm nay chỉ ba thứ khác nhau: vòng frontier của Work (`bin/fgos-runner.mjs`, `src/runner/loop.mjs`; retired, last at `51df4becd8`), Execution Core cộng dispatch (`src/runner/**`), và bộ lập lịch workflow (`src/workflow/runner.mjs`). Bản thân `src/workflow/runner.mjs` (retired; last at `3fda0e6433`) gói năm vai (helper ghế/handoff, vòng DAG, helper khoá, nguồn start, các verb của case). Owner nhận xét đúng.

**Quy ước:** trong từ vựng kiến trúc của spec này, từ *runner* đứng một mình không gọi tên vai trò hay component nào; khi trích dẫn tên cũ phải ghi rõ (Work driver loop / Execution Core / Playbook proposer). Các định danh vật lý đang sống — `bin/fgos-runner.mjs` (retired; last at `51df4becd8`), `src/runner/**`, `src/workflow/runner.mjs` (retired; last at `3fda0e6433`), hàng khoá `runner`, nhánh cấu hình `runner.*`, `docs/platform/runner/decisions/h-36d872fbb0e5.md#0049-p3b-work-không-còn-stage-work-chỉ-còn-bản-ghilifecycle-workflow-runner-là-sequencer-duy-nhất-đóng-a4` — giữ nguyên cho tới một bước L10 riêng được owner duyệt. Chữ "sequencer" bị thu hồi cùng 0049 §4.

| Tên trong spec | Nghĩa | Chỗ ở hôm nay (tham khảo, không khoá) |
|---|---|---|
| **Workflow** (component) | sở hữu hai thực thể *guide* và *case*, và phép admission | `src/workflow/**` |
| **Workflow guide** | định nghĩa có phiên bản mà tác giả domain/core sửa, đọc từ bản biên dịch (RUL-WF-45) | `domains/<d>/workflows/*.yaml` (các hội đồng ở `domains/council/workflows/*.yaml`), `core/workflows/*.yaml` ở cấp dự án; schema `definition.mjs`, `steps.mjs`, `loader.mjs` |
| **Workflow case** | một lần chạy một guide; là ledger | `.fgos/workflow-runs/<id>/events.jsonl`, `store.mjs`, `ref-digests.mjs` |
| **Admission** | một *phép* của Workflow (không phải component): activity được đề xuất có hợp lệ ngay lúc này | chưa có |
| **AdmissionPort** | giao diện do Execution Core khai, Workflow cài, entry tiêm vào | chưa có |
| **Playbook proposer** (bộ đề xuất playbook) | bộ đề xuất của chính harness cho guide mà mọi điểm đều listed-routes-only; đề xuất qua admission, không bao giờ là cửa thi hành | `advanceWorkflowRun` hôm nay |
| **Case verbs** | start, status (projection), answer (gắn digest subject), resume, close (mới) | `fgos workflow start|status|answer|resume` |
| **Execution Core** | Unit, `bind()`, cửa `fgos run`, pattern, confinement, receipt verify | `src/runner/execution/**` |
| **Work driver loop** | vòng chọn Work item; không bao giờ chọn activity bên trong một case | `bin/fgos-runner.mjs`, `src/runner/loop.mjs` (removed in `6943966d04`) |

Tách `src/workflow/runner.mjs` (retired; last at `3fda0e6433`) theo năm vai là việc của commit viết lại vòng lặp (mục 9), không phải đổi tên riêng; đổi tên vật lý `src/runner/**` hay `fgos-runner` là ý tưởng F13.

### 2.2 Thuật ngữ mô hình

| Thuật ngữ | Định nghĩa |
|---|---|
| **Milestone** | điều kiện có bằng chứng về một *subject* được khai. Trạng thái chiếu từ event: `unreached`, `achieved(subjectDigest)`, `stale(prior, current)`, `blocked(question)`. Nhiều milestone có thể cùng đúng. "Đã nhận yêu cầu" là một milestone; không có "bước 1". |
| **Subject** | tập artifact được khai của milestone (file, đường dẫn, cây của các đường dẫn đó, hoặc subject ngoài có tên) — không bao giờ là cả nhánh. |
| **Activity** | hành động nghiệp vụ có subject, milestone vào, output dự định, bằng chứng hoàn tất, hiệu ứng được phép. Chạy như một Unit hoặc một wave có giới hạn. Lặp lại là attempt mới, không viết lại lịch sử. |
| **Decision point** | điểm ở một milestone nơi các route được liệt kê: MUST, SHOULD + lý do, MAY instead, chính sách unlisted, cờ `listedRoutesOnly`. |
| **Approved frame** (khung được duyệt) | phạm vi và ngân sách đặt lúc duyệt: kết quả dự định, phạm vi và non-goal, hiệu ứng được phép và điểm consent, rigor floor, hạn mức theo đơn vị đếm được (RUL-WF-12). |
| **Reservation** | phần giữ chỗ admission tạo trước spawn: write path, worktree, bộ đếm khung, trần seat launch, ghế độc lập. Là runtime state cạnh ledger. |
| **Binding** | bản ghi "worktree này thuộc case này" (RUL-WF-27). |
| **Constrained case** | case đang mở có khung được duyệt và ít nhất một binding. |
| **Route / deviation event** | event ledger: decision point, route đã chọn (`should`, `may-instead`, `unlisted`), lý do khi bắt buộc, phiên bản guide, nối với kết quả. |
| **Receipt** | bằng chứng do người đánh giá có tên ghi: verify do harness chạy, verdict reviewer, câu trả lời gate. Văn xuôi của worker không bao giờ là receipt. |
| **Plan** | sản phẩm trung gian đầu vào (ak plan hoặc agent suy ra). Không cấp authority. |
| **Playbook** | guide mà các điểm đều listed-routes-only; MUST thật là độc lập, consent, phụ thuộc đầu vào (`council-lite`, `delphi`, `architecture-advisory`, `content-publish`). |
| **Playbook case / conductor case** | case do Playbook proposer lái / case do một agent điều phối (ví dụ `fgos-cook`) lái. Khác nhau ở cách giữ `advance` (mục 5.4). |
| **Loop** | một trong bốn động cơ nằm trong code: `solo`, `reviewed`, `panel`, `debate` |
| **Pattern** | lựa chọn có tên = loop + tham số mặc định + bất biến + một câu `promise`; khai trong config theo lớp project > global > shipped. Mỗi loop có một pattern shipped cùng tên với mặc định thường, nên `--pattern reviewed` vẫn chạy |
| **Params** | phần chỉnh của một pattern cho một unit |
| **Request** | giá trị `--params` / `--param` cho một lần dispatch |
| **Baseline** | selector mà chuỗi ưu tiên chọn khi không có request |
| **Pin** | collaboration hiệu lực lưu trong bản ghi unit (`unit.json`); `--resume` phát lại đúng nó |
| **Bounded wave** | cam kết chọn-việc mà agent đã chọn thứ tự bên trong (`--units`); không bao giờ là cách hiểu cả case. |

### 2.3 Đối chiếu CMMN (mượn từ vựng, không mượn engine)

| CMMN | Ở đây | Ghi chú |
|---|---|---|
| Case | Workflow case | tồn tại không cần Work |
| Case plan model | Workflow guide | |
| Milestone | Milestone gắn subject | thêm digest và `stale` |
| Sentry (entry criterion) | entry milestone của activity | không có phần `if` dạng biểu thức |
| Exit criterion | **không dùng cho thành công**; thành công là "completion evidence" | exit criterion của CMMN là kết thúc |
| Discretionary task | activity eligible mà agent có thể chọn hoặc không | eligible ≠ bắt buộc |
| Human task | gate consent/input; operation `human-only` | |
| Applicability rule | cột "Why / Do NOT use when" của route table | văn xuôi cho người đọc |

## 3. Actor và quyền

Phép tách authority: **chọn / cho phép / thi hành / chấp nhận.**

| Actor | Chọn | Cho phép | Thi hành | Chấp nhận |
|---|---|---|---|---|
| Owner | duyệt khung, trả lời câu hỏi được gom | — | — | consent ở gate; merge qua approve door |
| Domain steward | duyệt diff guide (SHOULD/MAY); MUST giữ authority cao hơn | — | — | chấp nhận đề xuất thăng/giáng route |
| Agent điều phối (conductor, ví dụ `fgos-cook`) | **chọn** activity và route kế tiếp | — | gọi hai cửa, luôn gọi tên case | — |
| Workflow (case + admission) | không chọn thứ tự (trừ Playbook proposer ở điểm listed-routes-only) | **cho phép** và ghi | — | ghi receipt có còn hiệu lực với subject hiện tại hay không |
| Execution Core | ai làm / model / persona / cơ chế (`bind()`) | thực thi điểm chặn tại cửa và cổng ghi qua AdmissionPort | **thi hành** Unit, pattern, commit trong `writes`, chạy verify | — |
| Người đánh giá có tên | — | — | — | **chấp nhận**: receipt là một event |
| Worker | lập luận bên trong Unit | — | sửa file trong phạm vi | không bao giờ |

## 4. Shared Entities

Bản ghi mới gọi id **bằng tên**, không có trường `runId` trần: `caseId` (hoặc `workflowRunId`), `unitRunId`, `assignmentId`, `attemptId`. Trước đây `unit.json` mang `workflow: {runId, stepId, unitId}` chỉ để truy vết; liên kết nay là `{caseId, activity, reservationId}`, do harness ghi lúc admission (bản ghi cũ vẫn đọc được qua cùng một hàm chuẩn hoá).

| Entity | Nghĩa | Chủ | Ai chạm |
|---|---|---|---|
| Workflow guide | mục đích; vai và cạnh tham vấn; milestone với subject, loại bằng chứng, authority chấp nhận; activity; decision point; bảng MUST và mục unenforced; route table; mặc định khung; tiêu chí đóng | Workflow (schema); domain/core (nội dung) | agent đọc; case pin snapshot |
| Workflow case | khung, binding, reservation, route/deviation, gate answer gắn digest, receipt, projection milestone, close | Workflow | Execution Core qua AdmissionPort; Work qua con trỏ `workflowRunId` |
| Binding | `{caseId, generation, worktreeRoot, commonDir, ref, state}` theo danh tính gốc worktree | Workflow | cửa đọc qua port |
| Unit, Unit run | hợp đồng một lần thi hành; liên kết `{caseId, activity, reservationId}` | Execution Core | Workflow đọc receipt |
| Approved frame | xem 2.2 | Workflow | Execution Core nhận trần seat launch của Unit |
| Work item | bản ghi nghiệp vụ tuỳ chọn: status lifecycle, claim/return, slot, settlement, tail `delivered → retrospective → cleanup → done` | Work Lifecycle | trỏ tới case |
| Plan | đầu vào, không authority | tác giả | conductor đọc như artifact |

**Phase và `person`.** Một phase của một item là một workflow mà route table của domain dẫn item tới; domain khai phase chỉ bằng workflow và route của nó, không có khai báo nào thêm cho allocator ([supervision spec §1.5](../supervision/spec.md#15-the-allocator)). Khoá `person` ở mức trên cùng của workflow nói phase đó cần người thế nào: `during` (làm cùng người) hoặc `after` (kết quả chờ người); bỏ trống thì phase chỉ cần máy. Cú pháp: `core/skills/fgos-workflow/references/definition-syntax.md`.

Rows owned by the workflow area, generated from `packages/component-authority/model/`:

<!-- generated:component-authority:workflow-shared-entities -->
Ownership rows owned by `workflow`: each thing a component declares it owns, with that component. <!-- rendered from packages/component-authority/model/ by `fgos coding authority render`; edit the model, never this block -->

| Entity | Owner | Owner doc |
| --- | --- | --- |
| workflow guide and case ledger | `workflow` | `docs/platform/workflow/spec.md` |
| admission port implementation | `workflow` | `docs/platform/workflow/spec.md` |
| reservations and route events | `workflow` | `docs/platform/workflow/spec.md` |
<!-- /generated:component-authority:workflow-shared-entities -->

## 5. Ranh giới component và authority

### 5.0 Ba hệ điều phối

Một chỗ nêu ranh giới này; spec của supervision và work-state trỏ về đây.

| | Triage | Orchestrator (keeper, watcher, supervisor) | Workflow |
|---|---|---|---|
| Trả lời | việc nào đáng làm nhất kế tiếp | có đủ chỗ và điều kiện không, rồi mở phiên | việc này làm gì tiếp theo |
| Giữ | cách tính outcome và impact, adapter theo domain nếu cần | sức chứa, claim, mở và dừng phiên, phát hiện kẹt, dọn dẹp | chặng, mốc, điểm rẽ, ai làm, thế nào là xong |
| Không giữ | chặng, sức chứa | giá trị của việc, chặng nào sau chặng nào | thứ tự giữa các việc, sức chứa |

Orchestrator chỉ biết hai câu hỏi và các câu trả lời, không biết tên chặng hay loại việc; mọi lối vào đi qua hai câu hỏi
đó. Mã chưa khớp ở những chỗ sau, thuộc row `p-ccrjnfiha7`: chuỗi item, thảo luận, plan và cách nhận ra item đang ở đâu
nằm trong mã supervision (`preparation` trong `pull_order.rs`, cùng chỗ với lọc theo ceiling); điều kiện đầu vào của
planner (`PLANNER_INPUTS`) và việc lead phải chờ duyệt (`keeper_form`) cũng vậy; row đã có `Done when`, làn nhanh và
standing order tới planner hoặc lead mà không qua bảng tuyến. Triage đã có lõi (`owner_lens` của crate work-item) nhưng
chưa là một component có tên và chưa có adapter theo domain.

### 5.1 Hàng của bảng ranh giới

- Hàng **Workflow** của [component-boundary.md](../component-boundary.md) ghi authority guide, ledger case, admission và binding worktree; hàng **`work-item`** của cùng bảng (Must not own) là chỗ Work Lifecycle từ chối stage/sequencing; hàng **Execution Core**: authority cho ai làm/model/persona/cơ chế, cửa chạy duy nhất, posture confinement, cổng ghi kiểm chứng được.
- **Authority admission nằm ở Workflow** (mục 5.2). Item coding vẫn do claim + step FSM tới cutover coding; hook `dispatch-decide` chỉ quyết *cơ chế*.
- Workflow đọc kết quả một Unit run qua [hợp đồng unit-run-result](../runner/contracts/unit-run-result.md) (`outcome` cuối cùng, `infrastructure`, `evaluations[]`, `binding.family`) và không tự suy lại điều nào trong đó; các bản đọc cũ còn lại nằm trong một module legacy (`src/workflow/legacy-ledger-read.mjs` (retired; last at `3fda0e6433`)).
- Liên kết `workflow` trong `unit.json` là provenance: cửa không đọc nó để cho hay từ chối gì. Chỉ `fgos workflow prune` đọc nó, để biết một Unit run có thuộc đúng case đang dọn không (RUL-WF-40).

### 5.2 Sau (điều spec khoá)

**Workflow** là authority duy nhất cho: (1) schema guide và snapshot được pin theo case; (2) ledger của case; (3) **admission**; (4) binding worktree và bộ đếm khung. Nó **không chọn thứ tự**. Nó cài AdmissionPort. Nó không bao giờ sở hữu ai làm/model/persona, cổng ghi tại điểm hiệu ứng, việc chạy verify, khoá, danh tính writer, merge hay status Work.

**Execution Core** giữ mọi thứ đang có và **sở hữu giao diện AdmissionPort**, không bao giờ sở hữu quyết định admission:
- port có ba phép hoặc tương đương: phân giải binding của worktree đích, admit một đề xuất, settle một reservation; một Unit run được `--resume` đi qua đúng phép admit đó một lần nữa (RUL-WF-47), không có phép riêng;
- `runUnit` nhận port qua options (cùng hình với cách nó đã nhận policy và đã từ chối trước `bind()` cho operation không khai);
- **mọi** caller `runUnit` có `writes` tiêm port **ngay khi land**: `bin/fgos.mjs` cho `fgos run`, Playbook proposer cho `fgos workflow start`, và các đường Work đang chạy hôm nay (Work driver loop, chọn operation, fanout, `fgos plan --validate`). Với đường Work, port là cài đặt thật của Workflow: tra binding của worktree claim, trả `unbound` khẳng định khi không case nào ràng — không stub. "Khi cutover coding" chỉ còn nghĩa: Unit của Work bắt đầu gọi tên case và activity; (removed in `471aa547aa`)
- cài đặt port nhận tuỳ chọn **một lần giữ `advance` đang có**: có thì không bao giờ acquire lại (Playbook proposer gọi `runUnit` trong lúc giữ `advance` suốt đời); không có thì mỗi phép acquire `advance` thử một lần;
- **fail-closed theo cấu trúc:** Unit ghi file (`writes` khác rỗng) tới `runUnit` mà không có port là lỗi; ghi đứng riêng chỉ hợp lệ khi port trả **khẳng định** `unbound`; "thiếu adapter" không bao giờ là `unbound`;
- port được tiêm ở cửa phải **còn có mặt ở cổng ghi** (nơi kiểm lại consent gắn subject lúc hiệu ứng): spec khoá đường tiêm này, không giả định nó tự trôi qua stack; một port rơi mất trong lúc chạy ghế làm phép kiểm thứ hai thành vô hiệu;
- admission chạy **sau khi pattern được giải, trước `bind()`**, vì trần seat launch tính từ pattern. Trần của pattern `debate` là hai bên × (một vòng, hoặc hai vòng khi `params.rebuttal` bật, mặc định) + một thẩm phán (`debateSeatLaunches`).

**Pattern `debate` (CollaborationPattern, cạnh `solo`, `reviewed`, `panel`).** Hai bên lập luận từ giả định đối nghịch, rồi một thẩm phán phán quyết; dùng khi một bên phản biện không đủ (`reviewed` chỉ có người tấn công, không ai dựng phương án đối lập, không ai phán). Ghế: `thesis` và `antithesis` (producer, chỉ đọc), `judge` (chỉ đọc, ngoài process như checker). Vòng 1 chạy song song và mù: `thesis` bảo vệ lập trường Unit nêu (hoặc câu trả lời mạnh nhất hiện có), `antithesis` đảo các giả định chịu lực rồi bảo vệ phương án đối lập tốt nhất, không dựng người rơm. Vòng 2 (`params.rebuttal: false` tắt) mỗi bên chỉ nhận lập luận vòng 1 của bên kia để trả lời. Thẩm phán đọc mọi lập luận và nêu bên nào đứng vững, mệnh đề nào sụp (trích dẫn), quyết định và điều gì làm đổi nó. Họ provider khác nhau giữa hai bên là ưu tiên mềm (`preferIndependentOf`); **họ của thẩm phán phải khác cả hai bên** (`independentOf` cứng): pool không xếp nổi thì lượt chạy kết thúc bằng từ chối `independence` có tên của `bind()`, không bao giờ có thẩm phán cùng họ âm thầm; hàng doctor `seat-binding-dry-bind` bind thử mọi ghế của workflow và báo thiếu đó trước khi chạy. Resume dùng lại ghế đã `pass` theo (vai, vòng). `params.roleTasks` ghi đè nhiệm vụ từng ghế (`thesis`, `antithesis`, `thesis-rebuttal`, `antithesis-rebuttal`, `judge`). Bảng vai ngoài process nằm một chỗ, `CHECKER_ROLES` trong `bind.mjs`. `group-cognition` dùng pattern này ở bước `dialectical-inquiry`; `action-synthesis` lấy phán quyết của thẩm phán làm cơ sở cho điểm đang tranh cãi.

Đặt admission vào Execution Core đã bị bác (cửa vừa chọn cơ chế vừa phán tính hợp lệ, trái Design Principle 7). Nới test A4 cho một module Workflow cũng bị bác (dạy Execution Core tên module Workflow, trái Design Principle 2).

**Work Lifecycle**: không sở hữu sequencing; authority thi hành và tiến độ của case trên ledger là Workflow; Work giữ status lifecycle, claim/return, slot, settlement và con trỏ `workflowRunId`. Step FSM coding vẫn là authority cho item coding tới cutover (N12).

### 5.3 Phân tầng và hai test phải giữ xanh

- Hướng phụ thuộc module một chiều: **Workflow → Execution Core**. Không file nào trong `src/runner/execution/**`, `src/runner/dispatch/**` hay barrel dispatch import gì từ `workflow/`; test A4 tại `test/architecture.test.mjs` (khối cấm import `workflow/` từ execution/dispatch) giữ nguyên.
- Theo thứ hạng manifest (entry 0 > use-case 1 > infra 2 > domain 3 > kernel 4): **predicate admission, projection và phần cài port ở infra hoặc thấp hơn**; **Playbook proposer và cửa ở use-case**; schema guide ở kernel.
- Mọi import mới mà schema kernel có thêm phải vào danh sách sáu file của test cô lập kernel `test/state/domain-registry-compiled.test.mjs` (deleted after e7cb13c089) trong cùng thay đổi.
- A4 phía Work không đổi: ledger của case không phải state của Work.

### 5.4 Holder-lock: `advance` theo Shape C (owner 2026-10-19)

Hôm nay `advance` giữ suốt `advanceWorkflowRun` và kiêm "lease sống" của tiến trình lái tách rời (status báo `running` hay "stale" theo ngưỡng 30 giây; answer/resume chỉ từ chối tiến trình thứ hai khi nó bị giữ). Owner chọn **Shape C**:

- **Conductor case:** `advance` giữ cho đúng một lần reserve hoặc một lần release/settle (reserve-then-release).
- **Playbook case:** Playbook proposer giữ `advance` **suốt đời** vòng lặp của nó; sống/chết của proposer = có người giữ `advance` (như hôm nay, test hiện có giữ nguyên). Đây là **thu hẹp công khai** của reserve-then-release và của song song qua cửa riêng (mục 7.4) cho playbook case.
- Hệ quả của C, chấp nhận có chủ đích: không ai ngoài proposer admit được vào một playbook case đang sống. Mọi dispatch **gọi tên một playbook case đang sống từ bên trong Unit của chính case đó** (ghi hay chỉ-đọc, `fgos run` hay `workflow start` mở case con) bị **từ chối theo tên** (`playbook-case-admits-via-proposer-only`), không chờ — chờ sẽ là vô hạn, vì proposer giữ `advance` trong lúc chờ chính Unit ấy. Dispatch chỉ-đọc lồng không gọi tên case là đứng riêng và không tính vào khung (mục 1.3). Không thêm hàng khoá nào; rank `advance` (80) không đổi. Không playbook nào hôm nay lồng cửa, và doctrine `core/skills/fgos-workflow/` mục 4 nói đúng luật này.
- **`answer` không bao giờ append ledger trực tiếp.** Nó (1) ghi file gate-answer như runtime state (độc quyền theo step, mang digest subject, bất biến sau khi tiêu), rồi (2) thử lấy `advance` một lần: lấy được → append event `gate.answer` và nhả (conductor case; hoặc playbook case không có proposer sống — khi đó đẻ đúng một proposer); bị giữ → trả về, và proposer đang giữ `advance` append event đó ở lần đọc lại kế tiếp (sau mỗi settle và một lần có giới hạn trước khi thoát), **trước** khi hành động theo câu trả lời. Câu trả lời tới ngay lúc proposer thoát được lần `resume` sau nhặt từ file.
- **`status` và `resume` theo loại case.** Playbook case: `running` = có người giữ `advance` (như hôm nay); `resume` đẻ proposer chỉ khi không ai giữ. Conductor case: `running` = còn reservation sống (attempt còn sống); không báo stale, không gợi ý resume chỉ vì `advance` trống; `resume` trên conductor case không đẻ tiến trình lái nào — nó chỉ nhặt file gate-answer chưa ghi vào ledger.
- **Proposer chết không phải là reservation được giải phóng.** Agent và supervisor có thể sống lâu hơn tiến trình điều khiển; reservation ghi file chỉ nhả sau khi attempt/miền chứa im lặng hoặc custody đã settle; proposer kế tiếp nhận các unit run còn sống trước khi thay việc của chúng.
- Bọc proposer thành một attempt dưới Run Supervisor (Shape B) bị bác: attempt lồng attempt, giam lồng giam; giữ làm ý tưởng F14.

### 5.5 Lưu trữ ledger, Store, Session Identity

- **Ledger giữ là JSONL dưới `advance` trong cutover này (owner 2026-10-19).** Không đăng ký consumer Store, không đổi rank. Làm cứng tại chỗ: append fsync trước khi nhả `advance`; bộ đọc từ chối (fail closed, điều kiện có tên, ví dụ `workflow-ledger-corrupt`) với mọi dòng không rỗng hỏng — hôm nay nó bỏ qua *mọi* dòng hỏng, nên hỏng giữa file làm `seq` trùng; chỉ một dòng cuối chưa kết thúc mới được khôi phục, và chỉ dưới `advance` trong một đường khôi phục tường minh.
- **Nếu F10 được chọn về sau** (owner đã định hình): chỉ *lịch sử bền* của case (mở, binding, route/deviation, gate answer có digest, receipt, milestone, close) được append, **sau** đoạn `advance` ngắn; **không re-rank**; reservation và binding sống **không bao giờ** thành event (chúng là runtime state, vô nghĩa trên máy khác).
- **Session Identity**: không đổi; không mang và không cấp authority; không trường danh tính Rust mới, không đổi envelope.

### 5.6 Có nên chuyển Rust? (N14)

> **Superseded 2026-12-15 by D-ADR0092 (Workflow moves to Rust in its own crate)** (§17): the review trigger below fired when the Execution Core door moved to
> Rust (program step S6a). Workflow moves to the crate `packages/workflow/rust`; the text below is kept as the
> record of the earlier decision.

**Không** cho predicate admission, projection và Playbook proposer trong spec này. **Có** cho những gì đã là Rust bên dưới: mutex `advance` (holder-lock), sống/chết process (Process Facts), custody attempt và lọc env (Run Supervisor); Store chỉ nếu F10 được chọn.

- Design Principle 4 nói về nền tảng toàn hệ: sự thật kernel một authority. Admission là quyết định đọc schema guide, chuẩn hoá `writes`, hỏi `bind()`; các cộng tác viên đều Node. Port riêng nó thêm một đường nối khác ngôn ngữ trên mọi lời gọi cửa mà không thêm bảo đảm nào, vì các bảo đảm N1 cần (khoá, holder sống, danh tính, append) chính là sự thật nền Rust đã cung cấp.
- RUL104 (tốt hơn, không to hơn): rework mục 9 là đổi hình bên trong `src/workflow` (deleted after e7cb13c089) và một cửa; thêm đổi ngôn ngữ nhân đôi bề mặt cutover.
- Khi cửa Execution Core chuyển Rust, **đánh giá lại** nơi đặt admission theo ranh giới port/custody thật, chi phí gọi đo được và việc dùng chung schema. Ngôn ngữ một mình không bao giờ kích hoạt việc dời. Một cửa Rust có thể dùng một port policy Node.

## 6. Business Rules

- **RUL-WF-1 (workflow mang hướng dẫn và ràng buộc; agent sinh thứ tự; harness kiểm).** Guide mang (a) và (b). Agent điều phối đề xuất (c) từng lựa chọn một. Harness admit theo trạng thái đã ghi và kiểm lại tại điểm hiệu ứng. Thứ tự sinh từ điều kiện milestone, không từ số bước.

- **RUL-WF-2 (milestone, không phải số bước; eligible ≠ bắt buộc; song song không cần khai).** Mỗi activity khai milestone vào và milestone nó tạo. Activity có mọi milestone vào `achieved` là eligible; agent chọn chạy hay không. Hai activity eligible có reservation rời nhau chạy đồng thời mà không ai khai song song (giới hạn cho playbook case: mục 5.4).

- **RUL-WF-3 (bẫy danh sách đánh số).** Tác giả viết flow tự nhiên. Khi chuyển thành guide, mỗi cặp bước liền kề được phân loại: *phụ thuộc đầu vào*, *consent*, *độc lập*, *an toàn tài nguyên*, *khuyến nghị tiết kiệm có lý do*, hay *thói quen viết*. Bốn loại đầu thành MUST (khi có guard) hoặc entry milestone; loại năm thành SHOULD + lý do; thói quen bị bỏ. Danh sách đánh số chỉ còn là mô tả đường SHOULD cho người đọc.

- **RUL-WF-4 (từ vựng quyết định, theo RFC 2119).** **MUST / MUST NOT**: nghĩa vụ cứng có lý do, subject, kiểm tra và authority chấp nhận; giữ bằng guard máy hoặc người đánh giá có verdict là event. **SHOULD**: route khuyến nghị kèm lý do; đi khác thì ghi lý do; hỏi người chỉ khi ngưỡng khung nói vậy. **MAY instead**: phương án thay đã duyệt; ghi lựa chọn, không đòi giải thích. Phép thử: "nếu agent đi đường kia, ta có muốn biết vì sao không?" Có → SHOULD; không → MAY instead.

- **RUL-WF-5 (route không có trong danh sách).** Được phép với lời biện minh được ghi, trừ khi điểm mang `listedRoutesOnly`. Vẫn qua mọi MUST, rigor floor, consent, phạm vi ghi và khung; không tự đặt executor hay nới khung. `listedRoutesOnly` là cờ có authority **trên decision point** (không trên milestone, không trong route table — ở đó chỉ là tài liệu) (N9). Projection không bao giờ loại đường đề xuất unlisted (N11).

- **RUL-WF-6 (không có guard thì không có MUST).** Nghĩa vụ cứng không gọi tên được guard máy hay người đánh giá có verdict là event thì viết là SHOULD và liệt kê trong mục **unenforced** của guide.

- **RUL-WF-7 (catalog đóng cho MUST do guide khai; N10).** Sáu primitive khởi đầu:

  | Primitive | Kiểm cái gì |
  |---|---|
  | `milestone-reached` | milestone trước `achieved` cho digest *hiện tại* của subject (không phải cả nhánh) |
  | `human-consent` | một grant của human gate door cho subject `case:<run>#<step>` ở digest subject hiện tại (`require`), kiểm lại khi hiệu ứng xảy ra |
  | `verify-receipt` | verify do harness chạy trên đúng cây/đường dẫn; `verifiedSha` tự khai của worker không phải receipt (0052) |
  | `write-scope-isolation` | `writes` trong khung, rời mọi reservation sống của cùng case; không phủ render slot, quota API hay lease account |
  | `independence-blind` | kiểm trên ledger rằng output ghế đồng cấp không đọc được với activity sau |
  | `frame-allowance` | bộ đếm được giữ chỗ trước spawn, gồm dispatch của conductor và wave lồng |

  Đánh giá ngữ nghĩa trở thành một activity mà receipt verdict được kiểm. Guard nền tảng (G2, floor và khoá persona của `bind()`, `writes` + commit do harness, cổng mutation trong linked worktree, confinement, gate consent và op `human-only`, approve door với Iron Law và verify sau merge, transition lifecycle) được **tham chiếu, không chép lại**. Primitive thứ bảy là một dòng ý tưởng tính năng, không bao giờ là biểu thức YAML.

- **RUL-WF-8 (chủ sở hữu ràng buộc).** Ba tầng: guard nền tảng (code), dòng MUST của domain (guide), giới hạn riêng của case (khung). Tầng hẹp chỉ *thêm* ràng buộc. Hai luật cứng mâu thuẫn thì hành động bị chặn, nêu tên cả hai.

- **RUL-WF-9 (một ledger).** Case là một Workflow run; tồn tại không cần Work. Case pin snapshot guide lúc mở; run đang chạy giữ snapshot khi guide đổi; thay đổi hợp đồng giữa chừng có chủ đích là hành vi của steward, ghi thành event. Sự thật để khởi động lại không cần chat: JSONL + guide được pin + khung còn lại; mọi file tiếp nối khác chỉ là view (L3).

- **RUL-WF-10 (admission theo trạng thái đã ghi; N6 với ngoại lệ Shape C).** Conductor case: admission giữ chỗ (`writes`, worktree, bộ đếm khung, trần seat launch, ghế độc lập) dưới `advance`, rồi nhả khoá; thi hành ngoài khoá; settle append receipt dưới `advance`. Playbook case: cùng các phép đó, nhưng chạy bên trong lần giữ `advance` suốt đời của proposer (mục 5.4). Hai reservation không thể chồng `writes` hay tiêu đôi khung. Không có giao thức CAS. Lời từ chối nêu tên điều kiện chưa thoả; đó là câu trả lời cho agent, không phải câu hỏi cho owner.

- **RUL-WF-11 (ràng buộc authority fail-closed trên dispatch ghi file; N1 — owner 2026-10-19 08:46; giao thức ngữ cảnh — owner 2026-10-19 12:20).** Dispatch ghi file trong một constrained case bị từ chối trừ khi mang authority đã kiểm của case. Giao thức:
  1. **Mỏ neo là ledger, không phải biến môi trường.** Mọi worktree mà activity của case được phép ghi đều có binding (RUL-WF-27). Cửa từ chối trước `bind()` một dispatch ghi file nhắm worktree đã bị ràng mà không mang authority của chính case đó.
  2. **Kiểm hội (conjunctive), không phải "gợi ý đầu tiên thắng".** Gom mọi tín hiệu có: tham chiếu case tường minh, ngữ cảnh case do cửa đặt trong env launch, binding của worktree đích (và, chỉ ở phía host, danh tính attempt). Mọi tín hiệu khác rỗng phải chỉ tới một case đang mở và thống nhất một `caseId`, hoặc được giải thích bằng reservation cha→con đã admit. Mâu thuẫn → `authority-context-conflict`. Id không biết, sai dạng, mơ hồ hay đã đóng trên lời gọi ghi → `authority-context-invalid`, không bao giờ rơi về đứng riêng. Thứ tự ưu tiên chỉ chọn ứng viên để tra; không bao giờ vượt binding đích hay reservation cha. Gọi tên một case hợp lệ khác vẫn cần reservation sống của case đó phủ worktree và `writes`.
  3. **Worktree đã ràng mà không có danh tính dùng được thì từ chối** (`bound-worktree-requires-case-authority`): env bị lột, conductor quên, executor chạy daemon — như nhau. Đứng trong thư mục không phải là admission. Env bị lột không dựng lại được attempt id.
  4. **Phân giải chạy ở cửa phía host.** Tra danh tính attempt (writer id → attempt → unit run → bản ghi Unit → reservation) chỉ là phép kiểm chéo phía host; hai trợ giúp chuẩn cho worker là tham chiếu tường minh và ngữ cảnh do cửa đặt.
  5. **Ngữ cảnh case do cửa đặt, không bao giờ kế thừa.** Cửa ghi id case và reservation vào env launch *từ reservation đã admit*; mọi biến case kế thừa bị lọc bỏ như biến phiên đang bị lọc (nếu không, worker của case A mở case B sẽ trao biến của A cho worker của B). Với executor không truyền env, id case đi cạnh writer id trong cấu hình được tiêm. Không đổi hợp đồng Rust.
  6. **Dispatch ghi file lồng từ một worker bị giam bị từ chối theo tên** (owner 2026-10-19). Worker bị giam thấy ledger chỉ-đọc (gốc `ro`) hoặc bị che hẳn (ghế blind); một view rỗng hay chỉ-đọc không bao giờ là `unbound`. Worker cần một writer con thì xin conductor. Dispatch chỉ-đọc lồng không bị ảnh hưởng. Relay phía host là ý tưởng F16, không cài.
  7. Unit đứng riêng hợp lệ khi port trả `unbound` khẳng định cho worktree đích và không tín hiệu nào chỉ tới case. Dispatch chỉ-đọc không bị N1 ràng; chỉ dispatch đã admit mới tính vào khung; conductor skill có nghĩa vụ gọi tên case ở mọi dispatch, kể cả chỉ-đọc — đây là luật của skill, không phải guard (mục 1.3).
  8. Playbook lồng, wave lồng và fallback provider tiêu khung cha, không nới được.

- **RUL-WF-12 (khung được duyệt và đơn vị đếm).** Khung đặt lúc duyệt (`validateApprove` với coding, `workflow start` với một case, chấp nhận plan với `fgos-cook`). Đơn vị đếm: (a) **Unit admission**: `dispatches`, `mutatingDispatches`; (b) **seat launch**: mỗi lần một ghế được launch, qua mọi vòng pattern và mọi lần thử fallback provider/account. Admission giữ **một lần** trần seat launch của Unit (ghế mỗi vòng × `maxRounds` × trần fallback mỗi ghế) và **giao trần đó cho Unit** như một bound cạnh `timeoutMs`/`maxRounds`; vòng launch ghế dừng ở trần; settle ghi số đã dùng và `frame-exhausted` một lần. **Execution Core không ghi ledger giữa chừng.** Cạn trần thì launch đang chờ không xảy ra; ghế giữ kết cục đã có (provider-limit giữ `fallbackExhausted`; vòng reviewed không launch được producer kế tiếp kết thúc ở đánh giá cuối). Từ `blocked` không dùng cho cạn khung. Sau crash, số dùng chưa chắc vẫn giữ là reserved. Số còn lại không biết thì từ chối dispatch ghi file kế tiếp. Khung mang `rigorFloor`, không `rigorCeiling` (N7; RUL95 (later sources only raise rigor)). Không trần tiền khi lượng dùng không đo được.

- **RUL-WF-13 (milestone gắn subject; N2).** Subject là tập artifact được khai, không phải nhánh. Bằng chứng không bị ảnh hưởng vẫn hiệu lực; thành tựu lịch sử được giữ; hiệu lực tính lại khi subject đổi (`stale`). Digest hiện tại không biết thì fail closed chỉ cho milestone đó. Milestone giao hàng: câu trả lời `verify` mang `testedDigest` (digest cây mà `verify` đã thử); cổng admission chép nó vào receipt và không tự tính digest nào; `readCaseProjection` đọc milestone là `stale` khi digest hiện tại của phạm vi ghi đã được thử khác nó. Kết quả không có `testedDigest` thì digest chưa biết và milestone không đạt. L9 giữ tách: Unit pass, đã tích hợp, đã merge, bền.

- **RUL-WF-14 (consent gắn subject).** Consent chỉ từ câu trả lời gate hoặc approve door. Event approval mang digest artifact lúc duyệt; lúc dùng so lại, lệch thì từ chối. Subject là artifact được duyệt, không phải markdown câu trả lời. Câu trả lời thứ hai không thay được approval đã tiêu (hôm nay file gate-answer bị ghi đè và bộ digest coi nó bất biến; cả hai đổi). Câu trả lời thông tin không thoả cổng consent; im lặng không cấp gì. **Nguồn consent là human gate door (2026-12-15, `docs/platform/human-gate/spec.md`):** admission và lượt drain gấp một round approve thành `gate.answer` đều hỏi `require` của door (port `requireConsent`, mặc định `doorConsent(mainRoot)`) cho subject `workflow-step` `case:<run>#<step>` ở digest round đã duyệt; tên từ chối giữ nguyên (`consent-missing`, `consent-stale`, `consent-subject-unknown`; mọi câu trả lời khác của door đọc thành `consent-missing` kèm text của door). `fgos workflow answer --approve` dẫn một grant đã phủ bước ở digest hiện tại, hoặc tự grant (chỉ owner trên kênh người: terminal không có agent CLI tổ tiên, dashboard, Claude hook); round giữ `approved` làm bản ghi và thêm `grant` (id `q-`), receipt `gate-answer` mang `stepId` và `grant`. Một round mang id `q-` mà door chưa grant không được gấp, nằm trong `refused` với mã của door, và không chặn câu trả lời thật của owner. Ledger vẫn không chuyển sang Store (RUL-WF-24 giữ nguyên). **Ngoài repository (quyết theo mặc định A của q-dwutzjmlz6, chờ owner trả lời chính thức; một câu trả lời B/C về sau mở thay đổi riêng):** `workflow start` ở thư mục không phải repository từ chối Workflow có cổng người (step `gate.kind: human` hoặc dòng guide `human-consent`) trước khi có run nào, mã `store-no-repository`, lời từ chối bảo chạy `git init`; Workflow chỉ đọc không có cổng người vẫn chạy ở đó (`src/workflow/case-start.mjs` (retired; last at `3fda0e6433`); xem `docs/platform/human-gate/spec.md` mục 11).

- **RUL-WF-15 (receipt verify).** Receipt verify do harness chạy, gắn đúng đường dẫn đã test. Tích hợp là subject mới cần receipt riêng.

- **RUL-WF-16 (độc lập trên ledger; N4).** MUST độc lập là kiểm trên ledger rằng output ghế đồng cấp không đọc được với activity sau. Khi cách mã hoá máy duy nhất là một pattern/wave với ghế blind, việc **đóng gói** đó bắt buộc: admission từ chối dạng không đóng gói và từ chối Unit sau có tham chiếu handoff tới output ghế blind. Admission không theo dõi việc đọc file của worker chỉ-đọc.

- **RUL-WF-17 (hiệu ứng ngoài; N5).** Xác nhận hiệu ứng ngoài (đã đăng, đã phát hành) nằm ngoài catalog: viết là unenforced hoặc receipt của người đánh giá có tên. "MUST NOT publish trước consent trên đúng bản copy này" cưỡng chế được; "đã đăng" thì không. Với coding, approve door cộng `mergedSha` là quan sát landing và vẫn là authority merge.

- **RUL-WF-18 (playbook là guide; không scheduler thứ hai; N3).** Mọi case có một cách hiểu admission. Playbook proposer tự đề xuất SHOULD duy nhất tại điểm listed-routes-only, *vẫn qua admission*. Với bảy playbook thảo luận, thứ tự quan sát được giống hệt hôm nay; khác biệt là bản ghi. MUST độc lập và consent của playbook giữ là MUST cho tới khi được phân loại lại có lý do và có authority.

- **RUL-WF-19 (findings là kết cục, không phải thất bại của case).** Milestone chẩn đoán chấp nhận `findings`; milestone giao hàng cần `pass` cộng receipt hiện hành. "Một Unit ngoài `acceptOutcomes` làm hỏng cả run" chỉ còn bên trong wave đã khai nó.

- **RUL-WF-20 (khi nào hỏi người).** Chỉ khi: thiếu ý định hoặc uỷ quyền thật; mâu thuẫn MUST không hoà giải được; điểm listed-routes-only không route nào khớp; điểm consent; hoặc giới hạn sắp bị vượt (số deviation trước khi hỏi là hạn mức khung). Câu hỏi được gom theo mẫu câu hỏi quyết định; nhánh bị chặn đậu, việc độc lập đã uỷ quyền chạy tiếp.

- **RUL-WF-21 (học từ deviation).** Route/deviation là event ledger. Retrospective so case tương đương theo kết quả đã verify, rework (bao lâu một milestone thành `stale`), số lần ngắt, thời gian/chi phí, sự cố luật. **Tần suất một mình không bao giờ thăng route.** Agent đề xuất diff guide kèm case dẫn và case ngược; steward chấp nhận trong phạm vi uỷ quyền; thay đổi MUST giữ authority cao hơn; run đang chạy giữ guide được pin.

- **RUL-WF-22 (plan là đầu vào).** Plan không cấp authority. Số phase không bao giờ thành MUST; phụ thuộc thật được phân loại theo RUL-WF-3. Dịch máy `--plan` bị thu hồi.

- **RUL-WF-23 (Work là vòng đời nghiệp vụ tuỳ chọn; N12).** Khi case ở trên ledger, authority thi hành và tiến độ là Workflow. Step FSM coding là authority cho item coding tới cutover; cutover chuyển mọi consumer và xoá đường cũ trong một thay đổi (L10).

- **RUL-WF-24 (một cửa ghi ledger, ledger làm cứng tại chỗ).** Mọi lần ghi ledger đi qua đúng một cửa giữ `advance`; file gate-answer và bản ghi binding là runtime state cạnh ledger, không phải lời ghi ledger; append fsync trước khi nhả `advance`; bộ đọc fail closed trên dòng hỏng không rỗng (mục 5.5). Ledger không được khai là consumer Store ở spec nào cho tới khi F10 được chọn.

- **RUL-WF-25 (không DSL luật).** Guide là schema dữ liệu khai báo; mọi luật là một dòng gọi tên một kiểm tra đã có. Không biểu thức nào do harness diễn giải.

- **RUL-WF-26 (nội dung tối thiểu của guide).** Mục đích; vai và cạnh tham vấn; milestone với subject, loại bằng chứng, authority chấp nhận; activity với milestone vào, output, hiệu ứng được phép; bảng MUST (mỗi dòng một guard) và mục unenforced; route table (lý do SHOULD, MAY instead, "không dùng khi"); chính sách unlisted theo điểm; mặc định khung và ngưỡng hỏi người; bằng chứng đóng. Guide được bắt đầu nhỏ. Tác giả: owner và agent qua hội đồng kiến trúc, hoặc lượt intake phân loại từng cặp theo RUL-WF-3.

- **RUL-WF-27 (bản ghi binding worktree).** Binding là bản ghi **theo danh tính gốc worktree** (realpath → thiết bị + inode của gốc, như lease `dispatch-cwd`; không theo thư mục con hay cwd tuỳ ý), mang `{caseId, generation, worktreeRoot, commonDir, ref, state}`; nhánh được ghi như trường kiểm toán, không có bản ghi nhánh độc quyền riêng (git đã từ chối checkout một nhánh hai nơi).
  - **Một tên file** theo danh tính worktree. Vòng đời dưới `advance` của case: tạo độc quyền với `state: pending` bên trong + fsync → event `binding` trên ledger + fsync → đổi `state` thành `committed` bằng ghi-tạm-rồi-đổi-tên đè **cùng tên**. Chỉ chủ (khớp `caseId` + `generation`) được ghi đè. Cửa đọc đúng một file. Tạo độc quyền là mutex liên-case; không cần hàng khoá mới.
  - **Thiếu bản ghi = `unbound`** (đường nóng không quét ledger). Bản ghi của case khác đang mở → `worktree-already-bound` (từ chối, không chờ). `pending` khi chưa chắc case còn sống, bản ghi hỏng, hay `generation` lệch → từ chối, không bao giờ `unbound`. Đối chiếu binding với ledger là **đường sửa chữa** (`doctor`/dựng lại view), không ở đường nóng.
  - Ràng lúc start, ở **mọi reservation ghi file**, và khi harness tạo worktree cho Unit trong lúc chạy. Không còn câu "binding rộng bằng `writes`": điều kiện là *không có worktree nào mà activity của case được ghi lại không bị ràng*.
  - Gỡ ràng chỉ sau khi attempt im lặng và chỉ đúng `generation` khớp, để một lần dọn trễ không xoá chủ mới. `close` khi còn attempt sống giữ nguyên độc quyền.
  - Binding là **view dựng lại được** từ ledger (L3); chỗ đặt do plan chọn.

- **RUL-WF-28 (case lồng).** Trừ khung cha là **một đoạn riêng** dưới `advance` của cha (ghi reservation vào ledger cha, nhả), **rồi** mới mở case con; không bao giờ giữ hai `advance` (cùng rank) trong một scope. Case con không mở được thì hoàn khung cha một cách idempotent. Với playbook cha đang sống, case con mở từ bên trong Unit của nó bị từ chối theo tên (mục 5.4); không có đường chờ.

- **RUL-WF-29 (mức độ qua params).** Mức hợp tác của một unit chủ yếu là `params` của một pattern; tên pattern mới chỉ dành cho một lời hứa (`promise`) khác. Selector đến theo chuỗi một-cửa: `unit` của activity làm baseline khi chạy trong case, rồi `unit` của step, rồi `--pattern` kèm `--reason` trong case; hai selector tường minh không khớp bị từ chối `selector-conflict`. Mặc định thay thế được (giá trị cụ thể hơn **thay**, không hợp) và sàn (số checker tối thiểu) luôn cộng dồn, không bao giờ last-writer-wins. `acceptOutcomes` của một unit được xét theo loop đã giải: loop phải là `reviewed`. Quyết định: D-ADR0074 (pattern catalog in config; collaboration degree is mostly params) trong mục 17.

- **RUL-WF-30 (khung mở lúc start chỉ thu hẹp; dispatch chưa bắt đầu thì hoàn lại).** `fgos workflow start --frame k=v,...` thu hẹp mặc định `frameDefaults` của guide cho case này, không bao giờ nới: số đếm chỉ giảm, `rigorFloor` chỉ tăng; một số đếm guide để cho người duyệt (`set-at-approval`) nhận đúng giá trị truyền vào; khoá lạ, giá trị không phải số nguyên không âm, hay `--frame` trên guide không khai khung đều bị từ chối trước khi tạo run. Một dispatch ghi file mà không ghế nào từng nhận brief (agent trong pane mất terminal trước khi có gì được gõ, hoặc launch bị bỏ trước đó) settle `not-started` và không tiêu `dispatches` lẫn `mutatingDispatches`, nên lần thử lại không bị `frame-exhausted` vì một lượt chưa làm gì; một lượt đã chạy rồi mới hỏng vẫn tiêu khung. Lý do: khung chỉ được thu hẹp sau khi duyệt (RUL-WF-12), nên một lượt mất oan không được ăn vào phần dự phòng.

- **RUL-WF-46 (kiểm một lần cho cả plan).** Activity khai `scope: plan` (chỉ với `effects: none`; `coding/deliver` khai cho `check-plan`) trả lời cho cả plan, không riêng một case. `workflow start --plan plans/<dir>` ghi `plan: { dir, mainCommit }` (HEAD của main checkout lúc mở) lên `case.opened`; settle của activity đó ghim milestone vào nội dung tác giả của plan (`subjectPlan`): `plan.md` và các file `phase*.md`, bỏ các khoá frontmatter và token trạng thái của bảng phase mà cửa work-item ghi. Case sau của cùng plan và cùng guide tự nhận mốc đó (`inherits` trên `case.opened`, kèm `checkedCommit`), kể cả khi case nguồn còn mở, ở worktree khác hay trên commit gốc khác, miễn nội dung plan trong worktree mới đúng nội dung đã kiểm và main không đổi file nào plan nêu (theo đường dẫn hoặc thư mục chứa nó, trừ chính thư mục plan) kể từ `checkedCommit`; không đọc được lịch sử thì kiểm lại. Lead head mở case qua relay luôn được host nhận `--plan` của chính plan đó. Chứng minh: `a_plan_scoped_check_is_taken_over_until_the_plan_or_a_file_it_names_moves` (`packages/workflow/rust/tests/admission.rs`).
- **RUL-WF-31 (case nối tiếp nhận lại mốc đã đạt, không làm lại).** `fgos workflow start --inherit <caseId đã đóng>` cho case mới nhận các mốc mà case cũ đã thật sự đạt, để không tiêu lại lượt đọc đã làm (khoá quyết định, validate, plan-check). Chỉ nhận khi mọi thứ mốc đó dựa vào chưa dịch: case nguồn đã đóng, chạy cùng guide (cùng digest), cùng request và cùng commit gốc. Chỉ những mốc do activity không ghi gì (`effects: none`) sinh ra mới được nhận, và không bao giờ nhận mốc mà một dòng `must` buộc vào cây hay người, hay mốc giao hàng; với `coding/deliver` đó là `plan-validated`. Nguồn và các receipt đi cùng event `case.opened` của case mới. Từ chối theo tên: `inherit-source-unknown`, `inherit-source-open`, `inherit-guide-differs`, `inherit-request-differs`, `inherit-base-differs`, `inherit-nothing`. Đường dẫn worktree không đóng vai trò gì (case nằm dưới gốc main); commit gốc của case mới là `HEAD` của worktree nó mở. Case nối tiếp không mang theo phê duyệt nào của owner: phê duyệt khung vẫn là câu hỏi một lần mỗi plan của lead. Vì nguồn phải đóng, các phase song song cùng một wave không nhận từ một case anh em còn mở; chúng nhận từ case judge/validate đã đóng trước khi chúng mở, khi worktree phase cùng rẽ từ đúng commit đó; một worktree phase rẽ sau khi một merge đã dời nhánh plan thì bắt đầu trên commit khác (`inherit-base-differs`) và tự chạy lại judge và validate. Chứng minh: `inherit_from_refuses_each_moved_condition_by_name_and_takes_over_only_what_may_be` (`packages/workflow/rust/tests/case_state.rs`), hai case phase `<plan dir>-p01`, `<plan dir>-p02` từ một nguồn đã đóng.

- **RUL-WF-32 (cổng cuối do runner chạy, không do ghế).** Sandbox của ghế checker chỉ đọc nên không chạy được cả bộ test; một hồi quy chỉ cả bộ test thấy sẽ lộ ở cổng cuối. `fgos workflow gate <caseId> --worktree <path> --writes <paths>` chạy lệnh kiểm của cả worktree như một dispatch ghi file đã admit (tính vào khung, cần binding và phạm vi ghi như mọi dispatch) nhưng không có ghế nào, rồi settle kết quả như receipt của một activity (`integrate` trừ khi `--activity` nói khác) qua đúng port mà một Unit dùng, nên receipt và digest subject đến từ một chỗ. `--writes` là các đường dẫn được test, tức subject mà digest trong receipt phủ. Lệnh là `verify` mà workflow khai trên activity đó (RUL-WF-35); thiếu lệnh đã khai, thiếu `--writes` hay thiếu worktree bị từ chối theo tên (`gate-command-missing`, `gate-writes-required`, `gate-worktree-missing`). Một lần chạy fail để mốc giao hàng chưa đạt và lệnh `fgos workflow gate` thoát bằng mã chuẩn của outcome (0 khi pass, 14 khi findings, 11 khi lệnh kiểm quá hạn, bị kill hoặc không chạy được: đó là lỗi hạ tầng, outcome `execution-failure`, không phải verdict, như `fgos run`), để script rẽ nhánh được; lệnh, mã thoát, thời gian và digest của output được ghi trên case. Không có gì tự gọi cổng này.

- **RUL-WF-33 (review độc lập đọc mảnh trước khi verified).** Trong guide coding, `review-item` chỉ cần `plan-validated`; `integrate` và các mốc sau vẫn đợi `child-verified`. Nhờ đó một review độc lập đọc được một mảnh trước khi nó verified hay land, và route review đề xuất tại `plan-validated` là route được liệt kê (`mayInstead`), không phải deviation. Hợp đồng nằm ở `domains/coding/workflows/deliver.yaml`; mốc `child-verified` giữ nguyên nghĩa receipt verify.

- **RUL-WF-34 (câu trả lời chỉ tới từ owner, chỉ tới một cổng đang được hỏi, không bao giờ tới mốc giao hàng).** `answer` bị từ chối khi chạy trong một worker đã dispatch (`currentDispatchDepth() > 0`, cùng câu từ chối và mã `nested-write-from-confined-worker` của port, bất kể view có ghi được hay không); bị từ chối theo tên khi step không phải cổng của guide (`gate-unknown`; cổng là `gate` của step hoặc activity mà một decision point mang `gate:` liệt kê), khi cổng chưa từng đậu (`gate-not-parked`) hoặc đã được trả lời từ lần đậu cuối (`gate-already-answered`); và không tới được mốc cần receipt verify. Bộ gom từ thư mục inbox kiểm **đúng các luật đó** dưới `advance` cho từng file round (cổng của guide, lần đậu đang mở, chế độ cổng, tên file khớp nội dung, chưa được trả lời); một round vi phạm không được gấp vào ledger, được liệt kê trong kết quả của bộ gom và không chặn cũng không thay câu trả lời thật của owner. Một mốc giữ receipt của mọi guard trên cùng subject (receipt của settle và receipt của câu trả lời cổng cùng nằm trong `receipts`). *Giới hạn nói thẳng:* một tiến trình không bị giam của chính user OS của owner vẫn có thể chạy `fgos workflow answer` ở độ sâu 0 hoặc ghi vào thư mục case; T6 làm mọi đường đó qua cùng các kiểm tra, nhưng chỉ một kênh agent không với tới (hook phía host của kế hoạch cổng hai tầng, owner 55/56, nơi "giới hạn cùng user OS" đã được chấp nhận) mới phân biệt được owner với tiến trình đó.

- **RUL-WF-35 (lệnh cổng khai trên workflow; tin cậy nói thẳng).** `fgos workflow gate` không có `--verify` và không có `--capability`, danh sách mảnh không có khoá `gate`; lệnh duy nhất là `verify` khai trên activity `integrate` (activity có `unit.kind: integrate`; `--activity` chọn activity khác thì dùng `verify` của activity đó) của workflow mà case chạy. Cổng đọc định nghĩa đã đăng ký tại checkout chính (workflow của dự án thắng bản đóng gói), không bao giờ đọc từ worktree đang bị kiểm, nên một nhánh không chọn được cách kiểm chính nó. `coding/deliver` khai `fgos coding verify`: dự án vẫn quyết "verify" nghĩa là gì bằng `verify.checks` trong config, đọc từ checkout chính; dự án cần cách khác thì ghi đè workflow. `capabilities.<capability>.verify` chỉ còn là kiểm của một unit. `propose` từ chối `gate-command-missing` khi guide đòi receipt verify cho cây đã ghép mà activity không khai lệnh, và không in dòng `workflow gate` cho guide không khai. Cổng chạy dưới custody worktree (không chạy khi worktree đang bị dispatch khác giữ).

- **RUL-WF-36 (Playbook không có cửa merge thứ hai).** Merge vào trunk chỉ qua approve door (coding) hoặc `landRunnerItem`; xem mục 17 "Playbook không còn bước `integrate`". Dòng `must` `consent-before-merge` và mốc `approved` của `coding/deliver` đã bỏ (mục 17, 2026-12-25); đồng ý của owner trên merge rủi ro cao vẫn do cửa land hỏi.

- **RUL-WF-37 (reservation được nhả khi im lặng; ghi file custody trước khi case đặt chỗ).** Lần giữ `advance` của một case trả lại reservation ghi file đã được chứng minh chết: worktree còn tồn tại, custody trống, không có bản ghi Unit run còn tiếp tục được, có hay không có inbox. Reservation chỉ đọc, không chứng minh được chết, hay của dispatch không phải Workflow thì không bao giờ bị nhả. Không còn file `reservations/*.json`; settle gỡ binding bằng event `binding` mới nhất của worktree trong ledger; binding sót do crash được case sở hữu nó sửa dưới `advance` của chính nó (`workflow-case-bindings` do Workflow đọc, `doctor --fix` chỉ ghi sentinel). `fgos run` ghi file lấy custody worktree **trước** khi case đặt chỗ nên worktree bận bị từ chối không để lại reservation. Hold đang bị giữ báo `case-advance-busy`. `advance.log` chỉ chứa tiến độ, không chứa kết quả JSON. Mỗi reservation settle một lần (run chạy tiếp có reservation mới, RUL-WF-47). **Settle thắng:** một settle thật được ghi nối tiếp sau một settle `not-started` đã có trên ledger (do tiến trình khác giữ case lúc nhả); chỉ settle đầu tiên gỡ binding, một `not-started` thứ hai hay một settle thật thứ hai vẫn bị bỏ, và phép chiếu đọc settle sau nên một Unit run đã xong không bao giờ bị đọc là chưa từng chạy.

- **RUL-WF-47 (một run chạy tiếp xin reservation mới; mỗi reservation settle một lần).** Settle của round bị chặn đã nhả reservation và gỡ binding, nên `--resume` của một run thuộc case xin admission lại, sau khi câu trả lời đã được nhận và custody worktree đã giữ, trước lần ghi đầu tiên. Run được nhận ra bằng `unitRunId` trên reservation cũ của activity; `unitId` chép từ đó. Mọi guard khác xét như đề xuất mới, trừ: reservation còn sống của chính run đó (run crash) được trả lại cho nó, không bao giờ tra theo activity và unit; không xét `wrong-brief-unanswered`; khi một reservation trước đã tiêu dispatch thì cái mới tốn 0 và hai kiểm "hết dispatch" bị bỏ qua (trần seat launch và `rigorFloor` vẫn xét); route không xét và không ghi lại; bị từ chối `run-superseded` khi một run sau, của bất kỳ activity nào, đã settle `pass` hoặc `findings` trên writes chồng lấn (gate run không tính). Từ chối thì ledger và bản ghi run không đổi. Lỗi giữa lúc được nhận và lần ghi đầu settle `not-started`. Run nhả reservation trước khi nhả quyền điều khiển của nó. Playbook proposer: resume bị từ chối vì lý do có thể qua thì step giữ nguyên, lý do ghi lên ledger (`unit.waiting`, hiện ở `status`), các step sẵn sàng khác vẫn chạy (một trong số đó có thể chính là thứ nó chờ), và `advance` dừng khi một lượt không còn gì tiến thêm; `run-superseded` hay case đã đóng thì step hỏng. Trước khi chạy recovery run, proposer settle reservation còn sống của run bị bỏ là `execution-failure` và đề xuất recovery gọi tên run nó thay.
- **RUL-WF-38 (resume chạy lại lỗi hạ tầng một lần mỗi lần gọi; phán quyết là cuối).** `fgos workflow resume` chạy lại một step hỏng vì hạ tầng (unit `execution-failure` hoặc `not-started`, không có đường ngoài phạm vi, không bị từ chối, không có ghế đã settle phán quyết) như một Unit run mới qua admission lại; unit ghi dùng lại worktree và nhánh đã ghi. Step kết thúc bằng phán quyết bị từ chối theo tên (`nothing-to-resume: step <id> ended <outcome>`). Không có retry tự động nào ngoài một lần thử lại brief mất của Execution Core. `unit.complete` không chép bằng chứng thô của ghế (nó nằm trong Unit run trên đĩa).

- **RUL-WF-39 (pin account không bao giờ chuyển ghế sang pool khác).** Quy tắc thuộc Seat Binding ([spec.md](../seat-binding/spec.md) mục 8, owner 71 3a, 72): pin chỉ áp khi lựa chọn đầu của ghế do pool đó phục vụ. Ghế của một workflow có lựa chọn đầu ở pool khác chạy không pin (provenance `account-pin-other-pool`); `fgos run --account X` mà lựa chọn đầu ở họ khác bị từ chối theo tên, thêm `--provider <họ của X>` để họ đó đứng đầu. Workflow không có quy tắc pin riêng. `fgos workflow status` luôn trả `seatProviders` cho mọi run (preset, `--units`, `--seats`): mỗi ghế đã xong một dòng gồm executor, họ, model và account, đọc từ binding đã nằm trên ledger, không có state mới trên đĩa; rỗng khi chưa ghế nào xong và với case conductor.

- **RUL-WF-40 (dọn case đã xong: dry run mặc định).** `fgos workflow prune [--older-than <N>d] [--apply]` (mặc định 14 ngày; tuổi sai bị từ chối `invalid-older-than`) và một lần dọn best-effort ở tuổi mặc định sau khi một case đóng hoặc hoàn tất, sau khi nhả hold của nó. Chỉ xoá case đã `case.closed` (hoặc ledger không có event case mà run đã `completed`) quá N ngày, cùng các Unit run mà ledger của nó nêu, theo thứ tự Unit run trước, ledger sau, dưới hold của case. **Giữ** case mở hoặc `failed`, case mà một case mở hoặc một binding gọi tên, và Unit run chưa settle, đang bị controller hay custody giữ, được case khác nêu tên, là link, hoặc ghi dưới case khác (`unit.json` phải gọi tên đúng case); không theo link nào; id lấy từ ledger đi qua `assignmentDir`. **Chỉ xoá khi cả case đi:** Unit run của một case chỉ bị xoá khi chính case đó được xoá; case phải giữ thì giữ mọi Unit run của nó (mỗi run liệt kê `case-kept`, dry run bằng apply), nên ledger được giữ không bao giờ nêu tên một run đã mất. Các lý do giữ cấp case là một bảng có thứ tự `KEEP_REASONS`. **Còn lại, đã chấp nhận (quyết định của lead, Q-6):** nếu một lần xoá hỏng giữa chừng thì để lại một run bị xoá dở; các lần dọn sau giữ nó là `unsettled` hay `unit-record-missing` cho tới khi được xoá tay, và ledger vẫn nêu tên nó. Không có cơ chế sửa (xoá hai pha hay thùng rác là cơ chế mới, không thêm). Unit run của `fgos run` đứng riêng (không case) không bao giờ bị dọn: chỉ được đo.

- **RUL-WF-41 (đổi pattern trong case là route unlisted; vòng phụ thuộc bị từ chối lúc nạp).** Admission của case quyết định việc đổi pattern: nó được admit như route `unlisted` (cần lý do, tính vào số lần lệch, bị từ chối tại điểm `listedRoutesOnly`); catalog pattern không tự từ chối việc đổi. Định nghĩa workflow có step chờ nhau theo vòng (`dependsOn`) bị từ chối lúc nạp và nêu tên các step.

- **RUL-WF-42 (`fgos workflow records --json`: một bản chiếu cho keeper, không đọc ledger lần hai).** Verb đọc-thuần `fgos workflow records [--json]` (`packages/workflow/rust/src/records.rs`, host route `apps/fgos/src/wiring/workflow.rs`) gấp từ projection case sẵn có (không có máy trạng thái thứ hai) thành bản ghi lịch (scheduling record, `packages/supervision/contracts/scheduling-record.v1.json`, [supervision/spec.md](../supervision/spec.md) 1.2): mỗi activity đang mở của mỗi case đang mở là một bản ghi `{ item: <caseId>, step: <activityId> }`. Activity đang mở nhận thứ đầu tiên khớp, theo thứ tự: case có status `failed` thì `hold: "case-failed:<outcome>"`; case là Playbook thì `hold: "case-driver:proposer"` (chỉ proposer của case được chạy step của nó); còn lại là `hold: "case-driver:conductor"`. Một case chỉ có một người điều phối: không activity nào của case mang `needs`, nên keeper không bao giờ tự start bước của case, chỉ phiên đang dẫn case giao (kể cả bước bind một capability như kiểm plan hay soát). Bản ghi có `hold` thì keeper giữ lại, không start và không hỏi supervisor bổ sung need; keeper vẫn bật lại lead đã chết qua nguồn `plans`. Run `failed` không sinh event nào; sau `resume` run không còn `failed` nên step trở về các luật trên. `waitingOn: { kind: person, ref: <question id> }` khi một cổng đang chờ và có id câu hỏi dạng `q-…` (cổng cũ chỉ có văn xuôi thì bỏ cả `needs` lẫn `hold`, không bao giờ dispatch qua cổng đó, để keeper báo cần phán đoán; riêng case `failed` vẫn giữ `hold: "case-failed:<outcome>"` và chỉ bỏ `needs`); `waitingOn: { kind: actor }` khi có reservation đang sống; `outcome` khi activity đã xong, bị huỷ hoặc rút (khi đó không còn `hold`). Keeper (nguồn `workflow-cases` của `watcher.schedulingSources`) gọi cùng hàm đọc đó trong process (`fgos_workflow::records`), không spawn verb, và kiểm bản ghi theo contract; nguồn lỗi được báo `source-unavailable`. Verb là route native của host (`packages/host-runtime/contracts/command-routes.json`, operation `workflow.read`).

- **RUL-WF-43 (a review or validate verdict carries its evidence shape, or it is no receipt).** At the settle of a
  conductor case, the `proof` of the reservation's activity, in the case's stored guide, names the result kind it owes
  (`review-verdict`, `gate-verdict`, `plan-check` or `none`). Every activity that names an operation declares one, and the load refuses
  a missing or unknown value, an `<step>/<operation>` its `steps` do not hold, and `effects: writes` under a read-only
  role (`declared_stamp::READ_ONLY_ROLES`); no operation name is known to the check. A stored guide with no `proof` (a
  case opened by a build that did not read the key) is still read by the two old names, `review-item` and
  `validate-plan`. For `review-verdict`, `gate-verdict` and `plan-check` the port reads each seat's `agentClaim` and its report (`handoff_reports::report_ref_of`) and asks
  `run_result::evidence::evidence_gaps`: a review names a candidate diff and a verify result in `evidenceRefs`, and
  carries a finding table its verdict agrees with (below); a validation scores the six reality-gate dimensions (mode fit, repo fit, assumptions, smaller path, proof surface,
  impact-analysis posture) PASS or FAIL, each with a concrete citation (an existing file, a URL, an `evidence:` /
  `diff:` / `verify:` / `test:` ref, a command), and backs every medium+ risk of the plan its Unit serves (risk table or
  `- name: level` list of `<unit.plan.dir>/plan.md` (the record holds `plans/<name>`), read in the Unit run's worktree; a Unit that names no plan owes no risk row) with a cited feasibility
  row, from claim keys (`realityGate`, `feasibilityMatrix`) or report lines. A `plan-check`, the short check that a
  ready plan still holds, answers two things, "still needed" and "still true", each with the same kind of concrete
  citation, from the claim key `planCheck` (`stillNeeded`, `stillTrue`) or report lines; it asks no gate score and no
  risk row. A plan that no longer holds is a `blocked` claim, which judges nothing and leaves the milestone unreached.
  When no seat has the shape, every
  verdict receipt of the settle carries `passed: false` and `evidenceGaps`, and every milestone the activity produces
  is refused `receipt-evidence-missing` with the gaps. The check is shape only: it never resolves a ref against a
  branch and is no proof; claims and reports are untrusted data, matched and never run. The rules are the Node
  operation choice's (`src/runner/operation-choice.mjs`, deleted in `471aa547aa`). The seat is told the form by the
  `validate-plan` task spec (`domains/coding/task-specs/validate-plan.md`), whose example claim is the one proof that the
  form passes this check (`the_validate_plan_task_spec_example_passes_the_reality_gate_shape_check`, row p-3garyquwvj): a
  one-hunk plan scores the same six dimensions as a large one.
  **The review finding table (D-ADR0097 (a review answers with a finding table; only an open P0 or P1 blocks)).** A review claim states `assessment.verdict` (`pass` or `findings`; the
  former `APPROVED | REJECT` words are retired) and `findings: [{id, severity, route, evidence, disposition}]`:
  `severity` is `P0` to `P3`, `route` is `patch`, `decision-needed` or `defer`, `evidence` is one non-placeholder
  line, and `disposition` is `open` as the reviewer writes it or the driver's `accepted`, `rejected` or `deferred`. A
  P0 or P1 row is open unless it is `rejected` or `deferred`. Only an open P0 or P1 row makes the verdict `findings`,
  which blocks the merge; a P2 or P3 row rides a `pass`. The shape check names as gaps: a verdict that is neither
  `pass` nor `findings`, a claim with no table (an empty list is the table of a clean `pass`), a malformed row (by its
  id, or its position when it has none), `findings` with no open P0 or P1 row, and `pass` with one. Blocking stays the
  reviewer's verdict: the receipt's `passed` still comes from the outcome, and nothing derives a second verdict from
  the table. A `blocked` review judged nothing, so its run has no verdict evaluation and its settle carries no receipt.

A worker that finds the brief or a premise of it wrong says so with `wrongBrief` (`problem`, `evidence`) on a `blocked`
claim; when to use it is the instruction unit `core/instructions/worker-wrong-brief.md`, not engine code. The unit ends
`blocked`, which is no retry, no fallback and no failure of the executor. It goes on only with the lead's answer:
`fgos run --resume <unitRunId> --reason "<answer>"`, or `fgos workflow answer` on a playbook step, which parks. A case
refuses another run of that activity (`wrong-brief-unanswered`) until then; the run itself, asking again (RUL-WF-47),
is not held back by it or by another blocked unit's claim, and a recovery run is not held back by the claim of the run
it replaces. A claim is cleared when the run, or the run that replaces it, settles with a real outcome, not when a
reservation is given back. That answer is the lead's, not a gate answer: it reaches no milestone, consents to nothing
and leaves the step's own approval as it is.

- **RUL-WF-44 (a validation is pinned to the plan it judged).** When a `gate-verdict` or `plan-check` activity, or one
  scoped to the plan (RUL-WF-46), settles and its plan can be read in the run's tree (the Unit run's worktree, else the
  reservation's, else the main checkout), every non-delivery milestone it produces takes the plan's **authored content**
  as its subject, the digest RUL-WF-46 defines, instead of the reports' digest. The plan is the one the Unit run's record
  names (`unit.plan.dir`, recorded as `plans/<name>`); a plan-scoped activity takes the case's `--plan` first. The
  achieved entry carries `subjectPlan: "<name>"`, `subjectRoot` (the tree it was read in) and the digest. The projection
  keeps both fields on the milestone (and an inherited case takes them over); `read_case_projection` digests the plan
  again (`digests::pinned_plan_digests`, in `subjectRoot` while it exists, else the main checkout). So an edit by the
  plan's author after its validation marks the milestone `stale` (RUL-WF-13) and admission refuses an activity that needs
  it `entry-milestone-stale` until a new validation pins the new content, while the frontmatter keys and phase-table
  status the work-item door writes leave it standing. The rule began as the Node runner's validate pin
  (`src/runner/operation-choice.mjs`, deleted in `471aa547aa`).

- **RUL-WF-45 (engine đọc bản đã biên dịch).** YAML là nguồn; engine, propose, keeper, doctor và cửa backlog chỉ đọc `compiled.json` (một file cho mỗi domain, và một file cho thư mục core khi core có workflow riêng). `fgos workflow compile [--check] [--dir <root>]` đọc `registry.yaml` và mọi workflow, chạy mọi kiểm tra lúc nạp (guide, `proof`, role, route table, id định nghĩa hai lần) và chỉ ghi khi tất cả qua; một lỗi thì không ghi gì và gọi tên mọi file hỏng. File giữ contract `domain-compiled` 1 và khoá `registry`, `workflows`, thêm `sources` (đường dẫn, sha256, thư mục của workflow đóng gói) và `loosened`. File không có `sources` là chưa biên dịch: workflow của nó bị từ chối theo tên kèm lệnh cần chạy. Workflow mà binary không đọc được vẫn ở trong catalog theo id kèm lý do: start bị từ chối, route table vẫn nạp, item của nó nhận hold `workflow-unreadable:<id>`. **Nới lỏng** (activity mất `proof`, thêm `effects: writes`, bị xoá khi đang nợ proof, role thôi chỉ đọc, hoặc mất một hàng `must`) so với bản đang hiệu lực (file của main checkout, kể cả khi đứng ở worktree liên kết) bị từ chối, trừ khi `--loosened-by <question id>` gọi một câu hỏi owner trả `Approve` có ref là plan hoặc một case của workflow; bản ghi `{activity, change, question}` nằm trong file và mất khi siết lại. Siết hay nới đều xét trên form đang hiệu lực: định nghĩa của project, cộng định nghĩa bản phát hành cho mọi id project không định nghĩa; nên gỡ một override là siết về bản phát hành, bản ghi của nó mất và lần nới lại phải hỏi owner. Riêng trong checkout nguồn của fgOS (nơi dựng ra bản phát hành sau; host trả lời) form đang hiệu lực chỉ là nguồn: xoá một workflow ở đó là nới lỏng, phải hỏi owner, bản ghi còn chừng nào workflow còn vắng (xoá workflow cuối của unit thì `compiled.json` ở lại, không còn definition, chỉ để giữ bản ghi), và route tới nó không còn được bản phát hành đỡ. Loại nới lỏng `approver-lost` xét theo từng persona trên cả form (ở bản ghi, `activity` là persona): persona cần owner ở form cũ mà form mới không còn cần, dù đổi ở người duyệt, milestone, output hay `runner`. `--check` cũng từ chối một nới lỏng so với main checkout mà chưa bản ghi nào che. `land.scope` rộng hơn không phải nới lỏng: trần ở bảng quyền giữ nó. Lần biên dịch đầu của một project so với bản phát hành, chỉ báo, không từ chối. Doctor: thiếu bản biên dịch là hàng fail (`--fix` biên dịch), bản chậm hơn nguồn chỉ cảnh báo. **Đọc một workflow:** `fgos workflow show <id> [--json]` (chỉ đọc) trả đúng một definition đang hiệu lực: mục đích, input/output, mỗi activity (role, skills, task-spec, entry, produces, effects, proof), decision kèm lý do, must, closure, và các hàng route dẫn tới và rời khỏi nó; nói definition là của project hay của bản phát hành, cảnh báo khi nguồn đã sửa mà chưa biên dịch, và từ chối id lạ kèm danh sách id đã biết. Người làm theo workflow đọc lệnh này; chỉ người sửa workflow mở YAML.

## 7. Luồng (Behaviors)

### 7.1 Mở case

Người gọi `workflow start` trên một guide (hoặc conductor mở case trên guide của domain sau khi đọc plan). Case ghi: snapshot guide, khung (mặc định guide, thu hẹp theo yêu cầu, không nới), binding các worktree đã biết, milestone `request-received` achieved với digest yêu cầu. Trả `caseId` ngay; playbook case có proposer chạy tách rời.

### 7.2 Một chu kỳ admission (conductor case)

1. **Quan sát**: agent đọc `status` (projection): milestone, route liệt kê eligible, đường unlisted, khung còn lại.
2. **Đề xuất**: agent chọn activity và route (`should` / `may-instead` / `unlisted` + lý do khi cần), gọi một trong hai cửa **có gọi tên case**.
3. **Cửa**: khi không có selector thì kế thừa `unit` của activity; áp request nếu có; kiểm mọi nơi mang tham số (activity, step, config, request); giải đúng một lần qua catalog trong config và ghim kết quả vào bản ghi unit; phân giải ngữ cảnh authority qua port (RUL-WF-11); từ chối theo tên nếu không hợp lệ, trước admission.
4. **Admission** (dưới `advance`, ngắn): entry milestone với digest hiện tại, consent cho hiệu ứng, MUST độc lập, `writes` rời mọi reservation sống, binding worktree, khung đủ; giữ chỗ; ghi event route/reservation, fsync; nhả khoá.
5. **Thi hành**: `bind()`, pattern, confinement; vòng launch ghế dừng ở trần được giao; commit trong `writes`; verify; cổng ghi kiểm lại consent qua cùng port.
6. **Settle** (dưới `advance`, ngắn): append receipt, số seat launch đã dùng, `frame-exhausted` nếu chạm trần; nhả reservation; projection tính lại.
7. **Thích nghi**: agent đọc lại projection và chọn tiếp.

### 7.3 Song song

Conductor case: hai activity eligible có reservation rời nhau (path, worktree, ghế) và khung đủ được admit lần lượt dưới khoá ngắn rồi chạy đồng thời. Trong một wave, Unit chung chuỗi write-base giữ thứ tự; chỉ Unit không có chuỗi base giữa chúng mới được giữ chỗ cùng lúc. Playbook case: song song chỉ trong những gì proposer tự admit.

### 7.4 Đậu một câu hỏi

Điểm consent, mâu thuẫn MUST, hay giới hạn sắp vượt làm nhánh `blocked(question)`; câu hỏi vào bộ gom. **Conductor case:** các activity eligible khác vẫn được admit qua lời gọi cửa riêng; `answer` ghi file gate-answer, lấy `advance` một lần và append `gate.answer`. **Playbook case (Shape C, thu hẹp công khai):** chỉ proposer admit; trong lúc proposer sống, không ai khác admit được; `answer` ghi file gate-answer, thấy `advance` bị giữ thì trả về; proposer append `gate.answer` ở lần đọc lại kế tiếp rồi mới hành động theo nó (mục 5.4). Câu trả lời consent gắn digest subject; câu trả lời thông tin không mở cổng consent.

### 7.5 Đóng case

`close` từ chối khi milestone kết thúc `stale` hoặc gate consent còn đậu. Đóng khi còn attempt sống không gỡ binding (RUL-WF-27).

**Playbook case tự đóng khi xong (owner 2026-10-19).** Khi một Playbook case chạy tới `workflow.complete` với kết cục `pass`, chính proposer đang giữ `advance` append `case.closed` theo đúng luật của `close` (cùng một hàm: từ chối khi milestone kết thúc `stale`, gỡ binding của attempt đã im lặng, giữ và nêu tên phần còn lại); một case không đóng được vì luật đó vẫn mở. Case fail, blocked hoặc đậu ở gate giữ mở, để `resume` và `answer` còn hoạt động. **Conductor case chỉ đóng bằng `fgos workflow close`**: không có tiến trình nào biết khi nào nó xong.

### 7.6 Khởi động lại không cần chat

Tiến trình lái mới đọc JSONL + guide được pin + khung còn lại + file gate-answer chưa ghi vào ledger; nhận các unit run còn sống trước khi thay việc của chúng. Playbook case: một proposer duy nhất được bảo đảm bởi việc giữ `advance` suốt đời; resume/answer đồng thời chỉ cho đúng một proposer. Conductor case: không có tiến trình lái để khởi động lại; conductor đọc `status` và tiếp tục; `resume` chỉ nhặt file gate-answer (mục 5.4).

### 7.7 Vòng học

Retrospective đọc route/deviation event → agent đề xuất diff guide kèm bằng chứng và phản chứng → steward chấp nhận → guide có phiên bản mới; case đang chạy giữ bản cũ.

### 7.8 Cửa vào của conductor: đề xuất khung, rồi mới mở case

Trước `workflow start`, conductor (ví dụ `fgos-cook`) chạy `fgos workflow propose`. Lệnh **chỉ đọc**: không mở case, không ghi event, không chạy gì, nên một đề xuất bị từ chối hay chưa duyệt không tốn dispatch nào. Phán đoán ở lại với agent đã đọc plan và code (chia mảnh, `verify` hẹp của từng mảnh, phụ thuộc thật; plan không cấp authority, RUL-WF-22); phép tính và tra bảng do mã làm, không làm tay.

- **Đầu vào.** Hoặc `--slices <file JSON>` (kèm `--plan`, `--guide`, `--worktree`, `--branch`), hoặc `--request "<text>"` với `--writes` và `--verify` cho yêu cầu không có plan; hai dạng không kết hợp với nhau. Các trường của bản kê mảnh và danh sách mã từ chối nằm ở [skill `fgos-cook`, `references/propose.md`](../../../core/skills/fgos-cook/references/propose.md); không chép lại ở đây.
- **Bảng loại mảnh là dữ liệu có phiên bản**: `domains/coding/slice-kinds.yaml` (đường ghi sang loại, capability, pattern, rigor, cùng ngưỡng của `--request`). Mỗi đường ghi lấy luật khớp có rigor cao nhất, mảnh lấy rigor cao nhất trong các đường của nó. Mảnh chạm hợp đồng, luật khoá, crate Rust, lock file, danh tính hay cửa ghi không bao giờ dưới `high`. Agent chỉ được nâng rigor của một mảnh ghi, kèm lý do, không bao giờ hạ dưới bảng. Mảnh thuộc loại không đảo được (dữ liệu, di trú, trạng thái `.fgos`) có rigor `critical`, **không được dispatch**: owner được hỏi trước từng mảnh, và mảnh phụ thuộc vào nó bị đậu phía sau.
- **Guide khi không nêu `--guide`.** Là tuyến `should` của dòng `plan:ready` trong bảng tuyến (`workflowFor`) của miền. Miền là fact `domain` của dòng backlog mà `source` của plan nêu (dòng cùng workType thì đọc dòng riêng của workType đó, không thì dòng `*`); không có dòng nào thì là miền duy nhất có dòng `plan:ready`. Không miền nào, nhiều miền, hoặc tuyến `should` không đúng một workflow: từ chối `guide-not-named`, câu từ chối nêu `--guide`. `--request` lấy miền theo cùng luật.
- **Khung được tính**, không đoán: số lượt ghi, lượt đọc, trần seat launch mỗi dispatch (đọc từ catalog pattern qua đúng bộ giải mà cửa `fgos run` dùng, nên khung đủ để cửa đó admit) và `rigorFloor`. Chừa sẵn lượt sửa cho mảnh `high`, một lượt dự phòng và lượt đọc; hằng số hiệu chỉnh nằm trong `src/workflow/propose-frame.mjs` (retired; last at `e12649b6f1`), không chép ở đây. Khi tìm được một case đã đóng cùng plan và commit gốc đã đạt đúng các milestone mà những lượt đọc trước các mảnh sinh ra (với `coding/deliver` là `plan-validated`), đề xuất kèm `--inherit` (RUL-WF-31) và bỏ các lượt đọc đó.
- **Miền và vai activity đọc từ case.** `propose` lấy bảng loại mảnh của miền (đoạn đầu của id guide) qua `domainCatalog` trường `sliceKindsPath`, và lấy activity theo vai (`implement`, ...) từ chính guide. Hai lượt đọc trước các mảnh (một lượt `solo` từ milestone đầu, một lượt `reviewed`) là tuỳ chọn: guide có lượt nào thì lệnh đó được phát, guide không có lượt `reviewed` vẫn hợp lệ; `implement` và `review` là bắt buộc. Capability của lượt đọc theo role của operation (`reviewer` thì `review`, còn lại `advise`), mục tiêu theo task-spec của operation (`judge-ambiguity` và `validate-plan` giữ câu riêng, task-spec khác được gọi tên). Phép nối tiếp case (`--inherit`) đòi đúng các milestone mà những lượt đọc đó sinh ra. Từ chối có tên: `slice-table-missing` (miền không khai bảng), `guide-activity-missing` (guide không khai activity của vai cần), `guide-activity-ambiguous` (guide khai nhiều hơn một activity của vai, nên lệnh không biết gọi cái nào).
- **Kiểm với thực tế**, từ chối có mã lỗi chứ không sửa ngầm: đường ghi tồn tại hoặc là file mới hợp lệ, hai mảnh không ghi chồng, đề xuất không thêm đường ghi nào (test chạm code đổi do lệnh kiểm của domain tìm và chạy), capability có trong catalog, rigor không dưới sàn khung. Đề xuất có từ chối thì `frame` rỗng và không có lệnh nào được đưa ra.
- **Đầu ra.** Văn bản (câu hỏi quyết định năm phần bằng tiếng Việt, rồi các lệnh) hoặc, với `--json`, `data` gồm `ok`, `frame`, `breakdown`, `slices`, `ownerFirst`, `parked`, `refusals`, `questions`, `commands`. Sau khi owner duyệt, conductor chạy `commands` theo thứ tự: tạo worktree, `workflow start` với `--frame` (RUL-WF-30), mỗi mảnh một `fgos run` gọi tên case, rồi `workflow gate` (RUL-WF-32). Với `--request`, kết quả chỉ là cỡ việc: `single-run` (một `fgos run`, không case), `manifest-needed` (viết bản kê mảnh), hoặc `shape-plan-first` (chưa đường nào được nêu: lập plan trước).
- **Plan contract check at takeover (2026-12-18).** With `--plan`, `propose` first asks the plan check of the pack that covers the plan (`backlog_host::plan_check`, the same door the land guard and `ready` use; for a coding plan `fgos coding plan check`) through the read port `ProposePorts::plan_contract`. A plan that breaks its contract, or that the check cannot judge, is refused `plan-contract-broken`, naming each rule the check reported; a plan no shipped pack covers is not checked. A passing plan's proposal carries `intent: { outcome, nonGoals }`, the text of its Outcome and Non-goals sections as the pack's check reads them, and the "what is happening" part of the owner's frame question shows it, so the approved frame holds the intended outcome and non-goals (§2.2).
- **Mã thoát.** 0 khi `ok`; 1 khi chính đề xuất mang từ chối; 4 khi gọi sai trước khi có đề xuất (`propose-source`, `propose-slices-unreadable`, `propose-guide-missing`), chỉ có thông báo trên stderr.
- **Không tự chạy sau khi đề xuất.** Duyệt là việc của owner; khung sắp bị vượt là điểm dừng và câu hỏi theo mẫu câu hỏi quyết định, không bao giờ là nới lặng lẽ (RUL-WF-12).

## 8. Tác động lên `fgos run` và `fgos workflow start`

| Trường hợp | Sau thay đổi |
|---|---|
| `fgos run` đứng riêng; port trả `unbound` cho worktree đích; không tín hiệu case | **Không đổi.** |
| `fgos run` chỉ-đọc, gọi tên case | admit không giữ `writes`; tính vào `dispatches`; MUST độc lập vẫn áp |
| `fgos run` chỉ-đọc, không gọi tên case | không chặn được, không tính vào khung (mục 1.3); conductor skill có nghĩa vụ gọi tên |
| `fgos run --writes` của conductor trong phiên owner | gọi tên case ở mọi dispatch; quên tên mà nhắm worktree bị ràng → `bound-worktree-requires-case-authority` trước `bind()` |
| `fgos run --writes` lồng từ worker **bị giam** | **từ chối theo tên** (owner 2026-10-19); worker xin conductor; dispatch chỉ-đọc lồng không đổi |
| dispatch ghi file với tín hiệu mâu thuẫn hoặc case đã đóng/không biết | `authority-context-conflict` / `authority-context-invalid` |
| `fgos workflow start <playbook>` đứng riêng | mở playbook case; Playbook proposer giữ `advance` suốt đời, đề xuất SHOULD duy nhất qua admission; thứ tự quan sát được giống hệt; mọi run đã lưu là playbook nên đây là đường **không được hồi quy** |
| `fgos workflow start --units` | giữ như cam kết chọn-việc kiểm trước. Đứng riêng: case của chính nó. Trong conductor case: wave lồng tiêu khung cha (RUL-WF-28). "Một Unit hỏng → hỏng" chỉ còn nếu wave khai nó |
| `fgos workflow start --frame` / `--inherit` | thu hẹp khung mặc định của guide, không nới; nhận lại mốc đã đạt của một case đã đóng cùng guide, request và commit gốc (RUL-WF-30, RUL-WF-31) |
| `fgos workflow gate` | cổng cuối do runner chạy lệnh workflow khai trên activity integrate, trên worktree của case, settle như receipt của một activity (RUL-WF-32) |
| `fgos workflow propose` | chỉ đọc: đề xuất khung, mảnh và chuỗi lệnh cho owner duyệt; không mở case (mục 7.8) |
| `fgos workflow start --plan` | **thu hồi** (L10); `fgos-cook` đọc ak plan như artifact và mở case trên guide coding |
| dispatch gọi tên một playbook case đang sống từ bên trong Unit của nó (ghi hay chỉ-đọc, kể cả mở case con) | **từ chối theo tên** `playbook-case-admits-via-proposer-only` (giá của Shape C, R8) |
| Skill trong phiên lái Work item (RUL94 (a Work driver step runs as a Unit)) và các đường Work khác gọi `runUnit` có `writes` | tiêm port thật ngay khi land; không case nào ràng worktree claim → port trả `unbound`, chạy như trước; tới cutover coding mới gọi tên case và activity |
| Edit/Write/Agent trong phiên khi case đang mở | **ngoài ledger** (owner 2026-10-19 chấp nhận); hook `dispatch-decide` chỉ quyết cơ chế; approve door giữ landing; hook đọc binding là F15 |
| Chi tiêu dưới cửa (vòng pattern, ghế, fallback) | trần seat launch giao cho Unit; settle ghi một lần |
| `fgos workflow answer` khi proposer sống | ghi file gate-answer, thử `advance` một lần, thấy bị giữ thì trả về; proposer append `gate.answer`; không đẻ proposer thứ hai |
| `fgos workflow status` / `resume` trên conductor case | `running` khi còn reservation sống; không gợi ý resume; `resume` chỉ nhặt file gate-answer |
| `fgos workflow status` | `status` là projection; `operations` đã xoá (D-R15, HARDEN 3j); thêm `close` (F6) |

**Không đổi tại hai cửa:** vẫn là hai cửa thi hành duy nhất; `bind()` là bên duy nhất chọn ai/model/persona; (hợp đồng đích: [spec.md](../seat-binding/spec.md) thành authority chọn ghế agent và workflow khai `seats:` tường minh cùng `tier` khuyến nghị, trên ghế hoặc trên unit (unit `tier` phủ mọi ghế của unit, ghế checker do pattern sinh gồm cả; chỉ định nghĩa workflow đã đăng ký được khai); code đổi cùng plan của nó, D-ADR0072 (Seat Binding: one authority for agent seat choice)); `writes` + commit do harness; approve door là authority merge; policy confinement phía đọc không đổi; flag không bị spec khoá.

## 9. Component, hợp đồng và kích thước (đo 2026-12-15, sau khi T6 đóng)

Workflow chạy trong host Rust (D-ADR0092 (Workflow moves to Rust in its own crate), mục 5.6): crate `packages/workflow/rust` giữ mọi quyết định, `apps/fgos/src/wiring/workflow*.rs` là cửa verb. Node chỉ còn bộ ba kernel định nghĩa (`definition.mjs`, `guide-schema.mjs`, `steps.mjs`, 860 dòng) cho caller T7 còn lại; nó đi cùng T7. Ngân sách Node của quyết định 71 hết hiệu lực vì code Node đã xoá. Cột "Gốc Node" là `wc -l` tại điểm rẽ nhánh `b7c0fa4f77`; cột "Rust" là `wc -l` dòng production (test nằm riêng ở `packages/workflow/rust/tests` và `apps/fgos/tests/workflow_verbs.rs`). Báo cáo đóng T6: `plans/261124-1026-harden-next-round/reports/phase-03k-close.md`.

| Component | Quyết định (một authority) | Hợp đồng và port | File Rust | Gốc Node | Rust |
|---|---|---|---|---|---|
| Guide | điều một guide hay định nghĩa Playbook được nói; catalog guard đóng; id và alias step; digest ref ghim | schema guide một nơi; loader một bước đi tầng | `definition/*`, `digests.rs` | 1 345 | 3 062 |
| Case ledger | ledger append-only (fsync, fail closed), fold thuần ra milestone/route/khung, file runtime, hold `advance`, đóng, dọn, status, records | một bộ đọc projection, một cửa đường dẫn run (`invalid-case-id`), ghi bền qua durable-file | `ledger/*`, `projection.rs`, `runtime.rs`, `lock.rs`, `close.rs`, `records.rs`, `status.rs` | 1 251 | 3 470 |
| Admission | lượt này có hợp lệ không; bảng MUST/SHOULD/route; reservation và settle; một binding mỗi worktree; receipt cổng | AdmissionPort chạy trong tiến trình host (`CasePort`); không còn peer qua tiến trình | `admission/*`, `bindings.rs`, `gate.rs`, `inherit.rs` | 965 | 2 667 |
| Conductor entry | biến mảnh thành một đề xuất cho owner; mở case dưới khung đã duyệt | `fgos workflow propose|start|answer|resume|close|prune|gate|status` | `propose/*`, `start.rs` | 2 171 | 4 009 |
| Playbook runner | thứ tự step, gate đậu, hand-off Unit, danh sách ghế | Playbook proposer trên engine `run_unit` trong tiến trình | `proposer.rs`, `handoff.rs` | 1 556 | 1 844 |
| Doors | phân tích đối số và advance tách tiến trình | `apps/fgos/src/wiring/{workflow,workflow_start,workflow_advance}.rs` | — | ≈ 145 | 2 314 |
| Doctor side | máy hay project cần gì để Workflow chạy | một hàng con trỏ mỗi component; hàng `workflow-case-bindings` do Workflow đọc | `apps/fgos/src/wiring/doctor/workflow.rs` | 238 | 1 104 |

Ròng của T6 (điểm rẽ nhánh đến 3k): Node production −12 050 dòng (`src/workflow` (deleted after e7cb13c089) 7 744 → 860, `src/runner/dispatch` 4 972 → `run-timeout.mjs`, seam `src/native/execution-door.mjs` 748 → 590), Rust +27 876 gộp cả test. Rust dài hơn Node vì kiểu tường minh, lỗi có tên và vector byte-compat; phần trả giá được nêu ở báo cáo đóng.

## 10. Ví dụ minh hoạ trước → sau

> **Tên trường trong các phác thảo chỉ để minh hoạ. Spec không khoá bố cục YAML.** Điều được khoá là hành vi quan sát được mô tả sau mỗi phác thảo.

### 10.1 `domains/council/workflows/council-lite.yaml`

**Trước** (47 dòng): một step `discussion`, một unit `deliberate` (`capability: delphi:propose`, `pattern: panel`, `blind: true`, ba roleTask panelist + synthesizer, contextRefs tới ba file posture). Vòng DAG chờ Unit, ghi `workflow.complete`. Thứ tự "ý kiến blind trước tổng hợp" nằm trong pattern panel; không gì trong run nói *vì sao*.

**Sau** (phác thảo):

```yaml
id: council-lite
kind: playbook            # mọi decision point listedRoutesOnly trừ khi điểm đó nói khác
milestones:
  - id: request-received   # subject: văn bản yêu cầu
  - id: positions-settled  # subject: ba report panelist
  - id: verdict-settled    # subject: report synthesizer
activities:
  - id: deliberate
    entry: [request-received]
    produces: [positions-settled, verdict-settled]
    unit:                  # giữ nguyên template hôm nay
      capability: delphi:propose
      pattern: panel
      blind: true
      contextRefs: [core/agents/council-assumptions.yaml, core/agents/council-ship-maintain.yaml, core/agents/council-feedback-loops.yaml]
      seats: [member-1, member-2, member-3, synthesizer]   # ghế khai tường minh, role producer ×3 + synthesizer ([seat-binding.md](seat-binding.md) mục 7.1)
      params: { roleTasks: { member-1: ..., member-2: ..., member-3: ..., synthesizer: ... } }   # khoá theo ghế
must:
  - id: independent-positions
    guard: independence-blind      # đóng gói một Unit panel với ghế blind là bắt buộc
    subject: positions-settled
    reason: một ghế đã đọc ý kiến ghế khác thì không còn là một lăng kính độc lập
closure: [verdict-settled]
frameDefaults: { dispatches: 1, mutatingDispatches: 0, seatLaunchesPerDispatch: 4, fallbackPerSeat: 2 }
```

**Một run sau thay đổi:** `workflow start council-lite` mở playbook case; Playbook proposer giữ `advance`, đề xuất `deliberate`; admission giữ 1 dispatch và trần 4 × 2 = 8 seat launch giao cho Unit; Execution Core chạy đúng Unit panel đó; settle ghi receipt, số launch đã dùng, `positions-settled` và `verdict-settled` achieved với digest report; close thành công; proposer nhả `advance`.

**Khác biệt quan sát được:** status hiện milestone kèm digest; run **không thể** tái tạo bằng ba `fgos run` tuần tự cộng lời thứ tư đọc chúng, vì `independence-blind` biến Unit panel đóng gói thành dạng duy nhất được admit; câu trả lời gate thứ hai không thay câu đã tiêu; khung từ chối dispatch ghi file. **Không đổi:** template, file posture, roleTask, ghế blind, start tách rời, cách giữ `advance`, ý nghĩa tám run đã lưu.

### 10.2 Sáu workflow coding ngắn và bảng route (ds-mjoeii6rtx DB1-DB5, DB7; thay `feature.yaml` và `bugfix.yaml`)

**Trước:** `coding/feature` (168 dòng) và `coding/bugfix` gánh cả đường đi của một item, từ discovery tới merge, trong
một case dài; chọn bước kế tiếp là việc của Work step FSM đã xoá (D-ADR0093 (xoá Work, không port)).

**Sau:** mỗi workflow là một chặng, khai `input` (artifact, status, root stage nó vào), `output` (các cặp artifact:status
nó để lại, hoặc `{items: discoveredFrom}` cho item nó phát hiện) và `runner` (`role` hoặc `case`, `ref`, `maxRounds`
tuỳ chọn). Kernel (`validate_workflow`) kiểm ba khoá này, từ chối khoá lạ, stage không phải root stage và trường
hạ tầng trong `runner`; workflow không khai chúng vẫn hợp lệ.

| Workflow | input (artifact:status @ stage) | runner | output |
|---|---|---|---|
| `coding/discover` | `item:init` @ discover | case `coding:discover`, 3 vòng | `discussion:settled` hoặc `discussion:open`; item `discoveredFrom` |
| `coding/investigate` | `item:init` @ discover, chỉ loại `bug` | case `coding:investigate`, 3 vòng | `discussion:settled` hoặc `discussion:open`, mang nguyên nhân và bằng chứng; item `discoveredFrom` |
| `coding/review` | `change:ready` @ execute, mở tay, không có dòng route | case `coding:review` | `review:recorded` (cùng task-spec `review-item` với `coding/deliver`) |
| `coding/shape` | `discussion:open` @ shape | role `shaper`, 1 vòng | `discussion:settled` |
| `coding/plan` | `discussion:settled` @ plan | role `planner`, 1 vòng | `plan:ready` |
| `coding/deliver` | `plan:ready` @ execute | role `lead` | `plan:done` (conductor guide: milestones tới `merged`, các `must` cũ của feature) |
| `coding/retro` | `plan:done` @ retrospective | case `coding:retro` | `learning:recorded` |
| `coding/cleanup` | `plan:done` @ cleanup | case `coding:cleanup` | worktree đã giao được dỡ (`must: platform:worktree-mutation-gate`) |

Bug khác feature ở chặng đầu: bảng route đưa `bug` tại `item:init` vào `coding/investigate` (tái hiện và chứng minh
nguyên nhân, không sửa mã) thay cho `coding/discover`; các chặng sau giống nhau.

**Biến thể theo loại việc.** Case mở cho một item ghi work type của item vào event `workflow.start` (`workType`); case
không ghi thì đọc như không có. Một decision có `variants.<workType>` thì case của loại đó đọc `should`, `mayInstead`,
`reason` của biến thể thay cho của dòng; đó là một phép tra theo khoá (`projection::decision_for`), dùng bởi route point
của case (nên admission theo đó) và bởi phép tìm gate, và không mã nào gọi tên một loại việc. `coding/shape` khai biến
thể `bug` chỉ tới `investigate-cause` cho tới khi mốc `cause-proven` đạt. Chỉ report `rooted` mới là claim `done`, vì
mốc không phải mốc giao hàng cũng đạt khi claim `done` có findings. `shape` do phiên chạy, không có case của item, nên ở
đó phiên đọc biến thể qua `fgos workflow show`.

`fgos workflow propose` không có `--guide` hỏi bảng tuyến này (mục 7.8). Nội dung của một workflow đóng gói được kiểm khi nó được nạp và được người review đọc, không bao giờ chép vào một test Rust.

**Bảng route** (`workflowFor` trong `domains/coding/registry.yaml`, DB3): khoá `artifact:status`, mỗi dòng theo workType
(`*` là mọi loại; dòng của đúng workType thắng dòng `*`) có `should`, `mayInstead`, `reason` bắt buộc; route là `none`
hoặc một workflow của chính domain. Kernel đọc bảng qua `definition::route_table` và từ chối bảng sai khi nạp.

**Ý định của owner** (`onIntent`, bảng **top-level** của `registry.yaml`, vì một dòng route không nhận khoá mới): khoá
theo workType rồi `artifact:status` như `workflowFor`, mỗi ô là `{ <từ ý định>: <workflow của domain> }`; workType không
có ô riêng thì lấy ô `*`. `onIntent` không được dùng làm tên workType.

**Hai luật workflow khai về head chạy nó** (`definition::laws`, hàm thuần, không nêu tên persona):

- *Ai cần owner* (`needs_owner`): persona cần owner khi nó là `runner` role của một workflow có output
  `discussion:settled` hoặc `plan:ready` và milestone đóng cần owner. `acceptedBy` đọc là các phần nối bằng `and`, mỗi
  phần là lựa chọn nối bằng `or`; cần owner khi có một phần chỉ là `owner`; chữ không đọc được thì cần. Form đang hiệu
  lực là definition của project, và của bản phát hành cho id project không định nghĩa. Form project **yếu hơn** bản phát
  hành (một persona bản phát hành đòi owner không còn bị đòi ở đâu, hoặc form project của một workflow đó không đòi ai)
  là một nghi ngờ: mọi head đều cần owner, cho tới khi loosening `approver-lost` của persona đó trỏ tới câu hỏi owner trả
  `Approve`. `needs_owner` và compile xét bằng cùng một vị từ (`laws::weakenings`): mọi form làm câu trả lời chặt đều là
  một loosening `approver-lost` mà compile hỏi owner và ghi lại, kể cả khi persona còn bị workflow khác đòi và kể cả ở
  lần compile đầu của project. Có definition không dùng được thì mọi head đều cần owner.
- *Được land gì* (`land_scope`): khoá top-level `land: { scope: [own, "new:<thư mục tương đối>"] }` của workflow.
  `own` là thư mục head được gắn; `new:` cho tạo thư mục mới ngay dưới thư mục nêu. Không khai là `own`. Từ khác,
  đường dẫn tuyệt đối, `..`, danh sách rỗng và `.fgos` bị từ chối khi nạp.

Host đọc hai luật này ở checkout chính, không bao giờ ở nhánh đang land (`apps/fgos/src/wiring/workflow_laws.rs`).
Mọi unit phải qua `verified_unit`; không qua được, hoặc không đọc được bản phát hành, thì mọi head cần owner (kể cả
secretary và supervisor) và nhánh discussion chỉ land thư mục của nó. Caller không phải head (keeper) không bị ảnh
hưởng.

- *Head được land nhánh* khi dòng quyền của persona khai worktree. Gắn plan: footprint của plan. Gắn discussion: thư
  mục của nó (`own`), cộng mỗi thư mục con trực tiếp của một `new:` mà nhánh đổi và merge base, đỉnh trunk lẫn đỉnh trunk
  của origin ở lần fetch cuối (nếu có; không fetch thêm, không đọc được thì coi là đã có) đều chưa có gì ở đó; thư mục khác dưới `new:` bị từ chối `land-branch-not-own`. Một `new:` nằm ngoài `writes` của head bị từ
  chối `land-scope-over-ceiling`, kể cả khi nhánh không dùng.

`compile::verified_unit` trả lời file đã biên dịch của một unit có đúng là kết quả của nguồn hay không, không ghi gì.

**Seam** (DB4, `records::records_of_item`): với một item (workType, artifact:status, ceiling, ý định, đầu vào còn
thiếu), seam chọn workflow kế theo thứ tự: hàng rào, ý định của owner, dòng bảng route. Ý định chỉ có hiệu lực khi do
owner nói và trạng thái đó có ô `onIntent`: từ ý định gọi tên workflow; vượt ceiling thì dừng ở ceiling; thiếu đầu vào
thì để phán xét kèm lý do; ô không có từ đó thì phán xét, không đoán. Trạng thái không có ô `onIntent`, hoặc ý định
không phải của owner, đi theo dòng route. Lý do chọn trả về bên cạnh bản ghi (`choice_of_item`), không nằm trong bản
ghi. Theo dòng route:
không dòng route nhưng cặp đó là output của một chặng thì ra bản ghi phán xét `next-workflow`; một route duy nhất có
runner `role` ra bản ghi cần role đó (kèm `maxRounds`); một route duy nhất có runner `case` khai `maxRounds` ra bản
ghi cần capability (`ref` của runner, kèm `maxRounds`), khởi bằng `fgos workflow start <workflow> --item <item>`; runner
`case` không khai `maxRounds` thì giữ (`hold: case-runner:<workflow>`); nhiều route / có `mayInstead` ra bản ghi phán
xét. Route nào có `input.stage` vượt `ceiling` của item bị bỏ; còn lại không route nào thì item dừng ở ceiling
(`stoppedAtCeiling` trong `fgos workflow records`; không bản ghi, không lỗi, không câu hỏi). Item `discoveredFrom`
không bao giờ được nối tiếp. Seam chỉ được nạp hai lượt bàn giao của cut 1 (DB6): plan `ready` và discussion `settled`
chưa plan nào gọi tên.

**`workflow start <workflow> --item <item>`** (workflow chạy bằng case có `maxRounds`, nhận `item:init`;
`coding/discover`, `coding/investigate`): host dẫn case của item tới cuối trong một
tiến trình. Caller cần owner theo luật workflow (`needs_owner`, trên) thì bị từ chối trước khi ghi gì
(`end-state-not-approved`: đặt discussion `settled` cần owner duyệt); keeper chạy ngoài head thì được. `--worktree` bị từ
chối, `--frame` bị từ chối trên case chạy tiếp. Mỗi item chỉ một start cùng lúc (khoá riêng của item cùng khoá `advance`
của case là bản ghi "đang chạy"; đang có tiến trình giữ thì `discovery-running`). Item đã có discussion thì trả lời bằng
nó và đóng case còn mở. Không thì mở case (ghi context ref `work:<item>`) hoặc chạy tiếp case đang mở (dùng lại verdict
case đã có; chưa có verdict mà khung đã tiêu hết thì đóng và mở case mới), chạy activity `should` chỉ đọc theo task-spec
và skill mà guide nêu (prompt mang nguyên văn cả hai, vì worker bị giam không đọc được thư mục
release). Kết quả tự nói discussion `settled` hay `open` (dữ liệu của claim, không theo tên workflow):
trường `discovery` (verdict `clear` thì `settled`) hoặc trường `investigation` (claim `done`, verdict `rooted`, đúng một
cách sửa thì `settled`; mọi trường hợp khác `open`, mang bằng chứng và điểm còn thiếu; `refuted` và `inconclusive` là
claim `blocked` vẫn viết discussion; host không đóng row, không hỏi). Với `discovery`, ba cách kết thúc:

| Kết thúc | Việc host làm |
|---|---|
| clear | ghi effort (từ `size`: light S, standard M, heavy L) và risk (từ `rigor`: low low, standard medium, high và critical high; chỉ khi `gate risk` trên footprint trả high mới nâng lên high; dòng `value-facts:` chỉ cấp mức và bằng chứng, effort hoặc risk ghi trên dòng khác với `size` và `rigor` thì không được dùng và không làm hỏng verdict; footprint rỗng là verdict thiếu phần) theo luật ghi của `value-facts.md`; viết và land discussion `settled` (quyết định, lệnh verify, bằng chứng); đóng case |
| unclear (đã xem hết mọi điểm mở, không đủ để kết luận) | viết và land discussion `open` với điểm còn thiếu và bằng chứng; không ghi fact; đóng case |
| lỗi, research chưa xong, không có verdict, verdict thiếu phần hoặc dùng từ lạ | không viết gì, case để mở; lần start sau chạy tiếp chính case đó |

Land bị từ chối thì verdict vẫn nằm trong case, lần start sau dùng lại. Discussion đã viết mà chưa ghi được status
(tiến trình chết giữa chừng) thì lần start sau land, ghi fact, ghi status và đóng case, không viết cái thứ hai.
Discovery không hỏi owner và không đổi status của item. Discussion xuất hiện trong lúc judge chạy thì không viết cái
thứ hai. Chữ của worker vào file chỉ dưới dạng trích dẫn (dữ liệu, không phải chỉ thị).

### 10.3 `domains/marketing/workflows/content-publish.yaml` (ngắn)

**Trước:** chuỗi `brief → draft → approval (gate) → publish`; gate người mặc định consent; publish ghi `content/published/**`.

**Sau:** chuỗi `brief → draft → brand-check → approval (gate) → publish`; milestone `brief-ready`, `draft-reviewed`, `brand-checked`, `copy-approved`, `publish-recorded`. Brief → draft là **SHOULD** ("nghiên cứu khán giả giảm rework"), **MAY instead** đi thẳng draft khi cập nhật nhỏ. MUST `human-consent` gắn **digest của đúng bản copy** trước activity publish; MUST `write-scope-isolation` trên Unit publish cục bộ. "Nội dung đã lên kênh ngoài" là dòng **unenforced** (RUL-WF-17). Sửa copy sau khi duyệt làm `copy-approved` thành `stale`; publish bị từ chối tới khi duyệt lại. Gate `dependsOn` cả `draft` và `brand-check`, vì digest duyệt chỉ tính report của các step đó. Unit publish có `verify` từ chối bài thiếu `source_piece` hoặc lấy nguồn từ một bài phái sinh.

## 11. Acceptance battery

### 11.1 Kịch bản quan sát được

1. **Hai writer va nhau**: bị từ chối lúc giữ chỗ, không phải phát hiện ở approve.
2. **Worker tự nhận đã được duyệt**: consent chỉ từ gate answer hoặc approve door.
3. **Test pass trên cây cũ**: receipt gắn đường dẫn đã test; tích hợp là subject mới.
4. **Artifact đã duyệt bị đổi**: so digest lúc dùng thì từ chối.
5. **Fallback cạn hạn mức**: khung gồm dispatch của conductor và wave lồng; số còn lại không biết thì từ chối dispatch ghi file; câu hỏi quyết định được gom.
6. **Route unlisted vi phạm MUST**: đề xuất được; hành động vi phạm bị từ chối.
7. **Gate đậu một nhánh của conductor case**: activity eligible khác vẫn được admit qua lời gọi riêng.
8. **Findings không kèm giao hàng**: không case nào hỏng vì một Unit findings.
9. **Khởi động lại không chat**: sự thật là JSONL + guide + khung; nhận unit run còn sống. Playbook case: `status` báo `running` khi có người giữ `advance`. Conductor case: `status` báo `running` khi còn reservation sống dù `advance` trống quá 30 giây, không gợi ý resume; `resume` không đẻ tiến trình lái.
10. **Guide đổi giữa run**: run giữ snapshot.
11. **Lột ngữ cảnh**: conductor trong phiên owner, và worker có shell con đã unset mọi biến, mỗi bên `fgos run --writes` nhắm worktree đã ràng mà không gọi tên case: cả hai bị từ chối trước `bind()` chỉ nhờ binding; executor không truyền env nhận id case do cửa đặt qua cấu hình tiêm.
12. **Không hồi quy playbook**: `council-lite` sinh cùng Unit, ghế blind, thứ tự như tám run đã lưu; bốn ghế launch dưới trần 4 × `fallbackPerSeat`.
13. **Cạn seat launch**: ghế giữ provider-limit với `fallbackExhausted`; settle ghi `frame-exhausted` một lần; bộ đếm khớp ledger; không ghi ledger giữa chừng.
14. **Một proposer**: resume/answer đồng thời cho đúng một proposer; `answer` lúc proposer sống không append ledger; event `gate.answer` xuất hiện trên ledger trước khi proposer hành động theo câu trả lời; câu trả lời lúc proposer đậu không bị bỏ rơi.
15. **Các workflow coding ngắn**: mỗi file khai `input`/`output`/`runner` và qua kernel; bảng route nạp được, dòng `bug` thắng dòng `*`; seam dừng một item ở ceiling mà không ra bản ghi (`packages/workflow/rust/tests/definition.rs`, `projection.rs`).
16. **Hai case ràng một worktree** (kể cả qua hai cách viết đường dẫn): case thứ hai bị `worktree-already-bound`.
17. **Crash giữa các bước binding** (sau `pending`, sau event, trước đổi tên): không bao giờ ra `unbound`; dọn trễ không xoá binding thế hệ mới.
18. **Case lồng** không mở được: khung cha được hoàn, không bao giờ hai `advance` trong một scope.
19. **Ghi lồng từ worker bị giam**: `fgos run --writes` bên trong một ghế bị giam bị từ chối theo tên; `fgos run` chỉ-đọc lồng vẫn chạy.
20. **Tín hiệu mâu thuẫn / case đã đóng**: từ chối với `authority-context-conflict` / `authority-context-invalid`.
21. **Ledger hỏng giữa file**: bộ đọc fail closed với điều kiện có tên; chỉ dòng cuối chưa kết thúc được khôi phục trong đường khôi phục tường minh.
22. **Proposer bị giết khi worker còn sống**: reservation không được nhả; proposer kế tiếp nhận unit run.
23. **Gọi tên playbook case từ bên trong Unit của nó**: `fgos run` (ghi hoặc chỉ-đọc) và `workflow start` gọi tên case đó từ một worker của case bị từ chối ngay với `playbook-case-admits-via-proposer-only`, không treo.
24. **Đường Work có port**: một bước Work driver (RUL94 (a Work driver step runs as a Unit)) có `writes`, worktree claim không bị case nào ràng → port trả `unbound`, bước chạy như trước; cùng bước thiếu port → bị từ chối.
25. **Proposer gọi `runUnit` khi đang giữ `advance`**: admit và settle dùng lần giữ đó, không tự từ chối.
26. **Binding một tên file**: hai case tạo binding đồng thời cho một worktree → đúng một thắng; worktree chưa từng ràng (không có file) → `unbound` mà không quét ledger.

### 11.2 Nghĩa vụ chứng minh cho plan

Test A4 xanh, không import `workflow/` từ execution/dispatch; Unit ghi file thiếu port bị từ chối; ghi đứng riêng chỉ qua với `unbound` khẳng định. Port tiêm ở `fgos run` được quan sát ở cổng ghi trong dispatch lồng. Mọi caller `runUnit` có `writes` hôm nay (cửa, proposer, đường Work) tiêm port thật ngay khi land; đường Work-step có test "có port, `unbound`, chạy như trước". Biến case trong env của controller không bao giờ tới worker mà cửa không admit vào case đó. Thứ tự playbook giữ nguyên trên mọi run đã lưu. Append fsync trước khi nhả `advance`.

## 12. Giữ / đổi / thu hồi

| Giữ | Đổi | Thu hồi cùng cutover (L10) |
|---|---|---|
| hợp đồng Unit; `bind()` và khoá persona; pattern và preset; task-spec; roleGraph; store run và snapshot; khoá `advance` (Shape C); start/resume tách rời; đậu gate; consent vs input; approve door; hai cửa; Work lifecycle | Workflow run: từ kê thứ tự sang admit activity do agent chọn; ledger làm cứng tại chỗ; Execution Core khai AdmissionPort; doctrine driver (`core/skills/fgos-workflow/`): phán route là của agent, cơ học và cưỡng chế là của harness; 0048 §2 và 0049 §4 bị supersede một phần | dịch máy `--plan`; "một Unit hỏng → cả run hỏng" như luật case; trường runner chết trong `feature.yaml`; cách đọc "coding chạy trên DAG runner" |

**Không đề xuất:** engine CMMN hay XML; dịch vụ policy; chấm điểm hay thăng route tự động; editor trực quan; DSL workflow hay ngôn ngữ predicate; bắt buộc có Work; cửa CLI thứ ba hay `fgos coordination` (đã gỡ trong 2180b4e72); CAS `expectedSeq`; cơ sở dữ liệu milestone; trần tiền khi không đo được; adapter marketing/video; port Rust admission/projection; component mới cho admission; framework admission tổng quát; allowlist import tên module workflow; token authority trong env; trường danh tính Rust mới; vòng import giữa cửa và proposer; cutover Store hay re-rank khoá trong lane này; hàng khoá lease mới cho proposer; coi thư mục attempt là Store stream; dùng lại `blocked` cho cạn khung; ghế chuyên gia ngoài.

## 13. Rủi ro còn lại

| Id | Rủi ro / việc mở | Ai |
|---|---|---|
| R1 | Giao thức ngữ cảnh authority đã đặc tả, chưa chứng minh: port có mặt ở cả hai cửa và cổng ghi; kiểm hội; từ chối worktree đã ràng không danh tính; lọc biến kế thừa; binding có generation sống qua crash ở mọi ranh giới; close khi attempt sống; từ chối ghi lồng từ worker bị giam; tiêm id case cho executor không truyền env; hai cách viết đường dẫn ra một binding | plan (nghĩa vụ chứng minh) |
| R2 | Cutover coding từ Work step FSM sang ledger: hai authority trong giai đoạn chuyển nếu không xoá đường cũ cùng đợt; kích thước chưa đo được | plan sau duyệt |
| R3 | Guide marketing và video bắt đầu với mục unenforced dài | steward domain |
| R4 | Ledger (lúc thiết kế) không fsync và bộ đọc bỏ qua dòng hỏng (có thể `seq` trùng); sửa tại chỗ trong plan | plan |
| R5 | Fold projection phải tất định khi replay | plan |
| R6 | N13–N17 và R1 đã có ba panelist, một synthesizer, một critique; ghế reviewer của critique chết vì lỗi provider; gói tập trung có một reviewer pass và hai lượt red-team | — |
| R7 | Hạn mức khung chỉ ở đơn vị cưỡng chế được; tiền chưa bị máy giới hạn | — |
| R8 | Giá của Shape C (quyết định owner 12:20), không phải lỗi spec: (1) không ai ngoài proposer admit được vào playbook case đang sống; (2) mọi dispatch gọi tên playbook case từ bên trong Unit của nó — kể cả chỉ-đọc, kể cả mở case con — bị từ chối theo tên, vì chờ sẽ là vô hạn. Doctrine `core/skills/fgos-workflow/` (worker gọi cửa) phải theo khi viết lại | chấp nhận có chủ đích (owner); viết lại doctrine: làn COOK |
| R9 | Ghi lồng từ worker bị giam bị từ chối; worker playbook cần writer con phải đi qua conductor cho tới khi có relay | chấp nhận có chủ đích (owner) |
| R10 | `visibility.json` báo `unconfined` trong khi launcher là bwrap; consumer tin nó sẽ phán sai. Đóng khi `visibility.json` khớp launcher cho cả ghế bị giam và không bị giam | làn Execution Core |
| Mở | Header `docs/platform/store/spec.md` còn ghi "Not started" trong khi ES 06 đã trên main | làn Store |

## 14. Điều kiện đảo quyết định

Mỗi dòng: ai quyết, **tín hiệu quan sát được** sẽ mở lại, và nếu mở thì đổi sang gì. Không dòng nào tự đảo; mở lại là một câu hỏi quyết định gửi owner (hoặc làn được nêu), kèm bằng chứng.

| Mục | Ai quyết | Mở lại khi (tín hiệu quan sát được) | Đổi sang |
|---|---|---|---|
| N1 — dispatch ghi file trong case bị ràng fail-closed | owner 2026-10-19 | run thật trong một thời gian dài không có va chạm chéo lời gọi nào và không vượt khung nào chỉ với luật đóng gói một wave | chỉ kiểm tại điểm hiệu ứng, đóng gói MUST chéo lời gọi vào một wave (bất đồng P2-no-admission) |
| S1 — N1 chỉ ràng hai cửa; ghi trong phiên ngoài ledger | owner 2026-10-19 | một sự cố có ghi trong phiên vào worktree đã ràng mà approve door không bắt, hoặc owner chọn F15 | hook trước công cụ đọc binding, từ chối Edit/Write/Agent vào worktree đã ràng khi phiên không gọi tên case (Claude Code) |
| R1 — ghi lồng từ worker bị giam bị từ chối | owner 2026-10-19 | worker playbook thường xuyên phải quay về conductor để có writer con, đo bằng số lần từ chối theo tên, hoặc owner chọn F16 | relay phía host nhận đề xuất từ worker và admit thay nó |
| R1 — binding chỉ theo worktree, nhánh là trường kiểm toán | hội đồng (mặc định) | một sự cố mà việc git từ chối checkout hai nơi không chặn được (ví dụ `git branch -f`, HEAD tách rời ghi vào nhánh của case) | thêm bản ghi danh tính nhánh độc quyền (bất đồng R1-branch-record) |
| R1 — tra attempt id chỉ là kiểm chéo phía host | hội đồng (mặc định) | có reader cho attempt id và giam nhìn được ledger | đưa vào thứ tự chuẩn cho worker |
| N13 — "Playbook proposer"; "runner" đứng một mình không gọi tên gì | owner 2026-10-19 | owner đổi ý khi duyệt; hoặc owner muốn spec khoá nơi đặt module | "Playbook driver"; hoặc đổi tên vật lý theo một bước L10 (F13) |
| N14 — admission/projection/proposer giữ Node; AdmissionPort do Execution Core sở hữu | hội đồng (mặc định) | cửa Execution Core chuyển Rust, **hoặc** chi phí gọi port đo được đáng kể trên đường nóng | *đánh giá lại* nơi đặt theo ranh giới port/custody, chi phí và việc dùng chung schema; ngôn ngữ một mình không kích hoạt |
| N14 — port thay vì nới test A4 | hội đồng (mặc định) | port không truyền được tới cổng ghi mà không làm nặng mọi chữ ký giữa đường | nới test A4 cho đúng một leaf admission (đã bị bác, ghi làm phương án hai) |
| N15/F10 — ledger giữ JSONL, không Store trong cutover này | owner 2026-10-19 | một sự cố cho thấy JSONL đã làm cứng dưới `advance` mất hay đảo lịch sử case, **hoặc** owner chọn F10 | lịch sử bền của case vào Store, append sau đoạn `advance` ngắn, không re-rank; reservation và binding không bao giờ thành event |
| F10 shape — append sau đoạn, không re-rank | owner 2026-10-19 | append sau đoạn chứng minh để lại khoảng hở lịch sử mà không đóng được bằng đối chiếu | append trong đoạn với re-rank `advance` (làn holder-lock, còn vướng rank seal) — bất đồng N15-substrate |
| N17 — Shape C | owner 2026-10-19 | một bên thứ ba cần admit vào playbook case đang sống, **hoặc** các dispatch gọi tên playbook case từ bên trong Unit của nó phải được admit, đo bằng số lần từ chối `playbook-case-admits-via-proposer-only` hay việc chờ/từ chối thật | Shape A: hàng lease proposer đăng ký trong scope riêng, `advance` ngắn cho mọi case; làn holder-lock đặt tên và rank; Shape A mất hiệu lực nếu làn đó không nhận hàng |
| N17 hệ quả — dispatch gọi tên playbook case từ bên trong Unit của nó bị từ chối | theo owner 2026-10-19 (Shape C) | như dòng N17 | hết hiệu lực cùng Shape C; dưới Shape A các dispatch đó được admit qua đoạn `advance` ngắn |
| Luật `answer` — không append trực tiếp; file gate-answer + thử `advance` một lần | hội đồng (mặc định, theo RUL-WF-24 và Shape C) | nếu N17 chuyển sang Shape A, hoặc một sự cố câu trả lời nằm trong file mà không bao giờ lên ledger | dưới Shape A: `answer` append dưới `advance` ngắn như mọi lời ghi khác |
| Port nhận lần giữ `advance` đang có | hội đồng (mặc định) | nếu N17 chuyển sang Shape A (proposer không còn giữ suốt đời) | bỏ tuỳ chọn; mỗi phép acquire một lần |
| RUL-WF-27 — tạo độc quyền một tên file là mutex liên-case, không hàng khoá | làn holder-lock (authority "ai giữ tài nguyên nào") | làn holder-lock đòi binding là hàng trong registry, **hoặc** filesystem đích không có tạo độc quyền nguyên tử | hàng lease theo worktree trong registry holder-lock |
| RUL-WF-27 — thiếu bản ghi = `unbound`; đối chiếu ledger chỉ ở đường sửa chữa | hội đồng (mặc định) | một sự cố binding bị mất mà case vẫn mở, khiến một ghi đứng riêng lọt vào worktree của case | đối chiếu ledger trên đường nóng cho các worktree có case mở (cần chỉ mục ngược riêng) |
| RUL-WF-28 — trừ khung cha trong đoạn riêng, rồi mới mở case con | luật rank của holder-lock (không thể giữ hai khoá cùng rank trong một scope) | không có | — |
| N17 — bác custody attempt cho proposer (Shape B) | hội đồng (mặc định) | proposer cần adopt/probe như một attempt và chi phí giam lồng được chấp nhận | F14 |
| S6 — trần seat launch giao cho Unit, settle một lần | hội đồng (mặc định) | trần giao trước không giữ được khung qua crash hay fallback dài (bộ đếm lệch ledger) | rút từng seat launch qua port (Execution Core ghi ledger giữa chừng) |
| N10 — catalog MUST đóng, sáu primitive | hội đồng (mặc định) | nhiều hơn vài domain mỗi bên cần một primitive riêng | dạng mở; trước đó mỗi primitive mới là một dòng ý tưởng tính năng |
| N5 — hiệu ứng ngoài unenforced hoặc người đánh giá | hội đồng (mặc định) | một primitive quan sát adapter được chọn và đo (F8) | publish/release thành milestone thật |
| N3 — playbook là guide listed-routes-only, không scheduler thứ hai | hội đồng (mặc định) | một playbook cần route thay thế thật ở một điểm (đo bằng deviation bị từ chối lặp lại) | bỏ `listedRoutesOnly` ở đúng điểm đó với SHOULD + lý do; không bao giờ thêm scheduler |
| N9 — `listedRoutesOnly` chỉ có authority trên decision point | hội đồng (mặc định) | không có | — |
| N2 — subject là tập artifact, không phải nhánh | hội đồng (mặc định) | một subject không khai được thành tập artifact (đo bằng milestone `stale` sai) | subject ngoài có tên với người đánh giá |
| N4 — độc lập trên ledger, đóng gói bắt buộc | hội đồng (mặc định) | có cách mã hoá máy khác cho độc lập ngoài một pattern/wave | bỏ ép đóng gói cho MUST đó |
| N6 — reserve-then-release cho conductor case | hội đồng (mặc định), thu hẹp cho playbook bởi N17 | nếu N17 chuyển sang Shape A | áp đều cho mọi case |
| N7 — `rigorFloor`, không `rigorCeiling` | hội đồng (mặc định) | không có (theo luật rigor chỉ tăng) | — |
| N8 — case không có Work là một Workflow run, dùng `advance`; không khoá thứ ba | hội đồng (mặc định) | không có | — |
| N11 — projection không loại đường đề xuất unlisted | hội đồng (mặc định) | không có (luật unlisted của owner) | — |
| N12/N16 — Work tuỳ chọn; `feature.yaml` giữ phần lifecycle tới cutover | hội đồng (mặc định) | cutover coding land | xoá phần lifecycle trong cùng thay đổi (L10); đã xảy ra: Work xoá (D-ADR0093 (decision 78 is delete Work)), `feature.yaml` thay bằng sáu chặng ngắn 2026-12-17 (mục 10.2) |
| Không pilot trước engine | hội đồng (mặc định) | owner muốn giao hàng bắt đầu bằng các đối tượng nhỏ trước khi nối admission (bất đồng P2-pilot-first) | đổi trình tự giao hàng, không đổi mô hình |
| Bác CMMN đầy đủ | hội đồng (mặc định) | nhu cầu trao đổi hay công cụ với bên ngoài được chứng minh | engine CMMN |
| D-ADR0070 (workflow guide + admission ledger) — supersede một phần 0048 §2, 0049 §4 | owner 2026-10-19 (duyệt spec 12:32) | bằng chứng mới cho thấy agent chọn thứ tự làm mất authority mà 0049 đã đóng (ví dụ hai bên cùng quyết thứ tự cho một case) | một record mới supersede D-ADR0070 (workflow guide + admission ledger); không sửa tại chỗ |
| R10 — theo dõi `visibility.json` | làn Execution Core | `visibility.json` khớp launcher cho cả hai loại ghế | đóng mục |

## 15. Ý tưởng tính năng (RUL104 (tốt hơn, không to hơn) — owner đã chọn 2026-10-19 12:35)

| # | Ý tưởng | Vấn đề thật (bằng chứng) | Lợi ích | Owner chọn (2026-10-19) |
|---|---|---|---|---|
| F1 | Projection milestone gắn subject (digest; gate và receipt gắn hash) | `dependsOn` chỉ thấy step xong; duyệt A không phải duyệt B; bộ digest bỏ qua gate answer | route thích nghi không dùng bằng chứng cũ; một fold trong store sẵn có | **chọn** — lõi của cutover này |
| F2 | Khung với hạn mức cộng dồn, trần seat launch giao cho Unit | hạn mức mỗi Unit reset khi conductor mở thêm Unit | tự chủ có giới hạn qua retry, fallback, wave lồng | **chọn** — lõi của cutover này |
| F3 | AdmissionPort + giao thức ngữ cảnh authority + binding (N1, luật owner đã chấp nhận) | run id tuỳ chọn là đúng kiểu hỏng của chuỗi 6.4 | authority kế thừa thành thật; vẫn hai cửa | **chọn** — lõi của cutover này |
| F4 | Event route/deviation; SHOULD/MAY có cấu trúc | không bản ghi nào nối mặc định, lý do, kết quả | audit và học không cần dịch vụ chấm điểm | **chọn** — lõi của cutover này |
| F5 | "Không guard, không MUST" với mục unenforced | MUST văn xuôi đã trượt ba lần | khoảng trống lộ lúc viết | **chọn** — lõi của cutover này |
| F6 | `status` như projection, verb `close` | case thích nghi không có "mọi step xong" | một chỗ đọc điều gì hợp lệ bây giờ | **chọn** — lõi của cutover này |
| F7 | Reserve-then-release cho conductor case | giữ `advance` suốt thi hành cấm song song | song song-khi-eligible không cần CAS | **chọn** — lõi của cutover này |
| F8 | Primitive quan sát adapter cho hiệu ứng ngoài | sáu guard không thấy ngoài repo | publish/release thành milestone thật; **hoãn** | **hoãn** — mở lại theo điều kiện ở mục 14 |
| F9 | Thu hồi `--plan`, trường runner chết, "một Unit hỏng → hỏng case" | hai mô hình một từ; dịch `writes` rỗng không an toàn | ít trường, một mô hình | **chọn** — lõi của cutover này |
| F10 | Lịch sử bền của case vào Store (hình dạng owner đã định ở mục 5.5) | JSONL không fsync, không chia sẻ máy | bền và lịch sử liên máy không dời lease; **không thuộc cutover này** | **không thuộc cutover này** (owner 2026-10-19 12:20) |
| F11 | Làm cứng JSONL tại chỗ (fsync, bộ đọc fail closed) | bộ đọc bỏ qua mọi dòng hỏng, `seq` trùng | đúng bằng chứng, không substrate mới — owner đã chọn cho cutover này | **chọn** — lõi của cutover này |
| F12 | Tách `src/workflow/runner.mjs` (retired; last at `3fda0e6433`) theo vai trong commit viết lại | một file năm vai | đọc và review dễ; không tốn thêm | **chọn** — lõi của cutover này |
| F13 | Đổi tên vật lý `fgos-runner` / `src/runner/**` | "runner" chỉ ba thứ | dễ tìm; một bước L10 sau | **sau khi lõi land** — một bước L10 riêng |
| F14 | Proposer như attempt có giám sát (Shape B) | không adopt/probe được proposer | đổi lại một loại launch không phải agent và giam lồng | **hoãn** — mở lại theo điều kiện ở mục 14 |
| F15 | Hook trước công cụ (Edit/Write) đọc binding | ghi trong phiên nằm ngoài ledger (mục 1.3) | đóng lớp sự cố 6.4 cho Claude Code; codex/pi/omp/agy không có hook | **hoãn** — mở lại theo điều kiện ở mục 14 |
| F16 | Relay phía host cho dispatch lồng từ worker bị giam | gốc chỉ-đọc và mặt nạ tmpfs làm admission trong worker bất khả | worker playbook có writer con không qua conductor | **hoãn** — mở lại theo điều kiện ở mục 14 |

## 16. Bất đồng được giữ nguyên (không lấy trung bình)

| Nhãn | Người giữ | Lập trường | Vị trí của spec |
|---|---|---|---|
| P2-no-admission | panelist 2 | không có bước admission; chỉ kiểm tại điểm hiệu ứng; đóng gói MUST chéo vào một wave; xây admission chỉ khi pilot thấy trượt | bác như hợp đồng production (owner chấp nhận N1); giữ làm áp lực khống chế; không tuyên bố panelist 2 đồng ý |
| P2-pilot-first | panelist 2 | pilot khung-văn-xuôi trước engine | owner gặp ở plan |
| P2-coding-cutover | panelist 2 vs panelist 1, 3 | dời coding sang ledger là cutover có rủi ro | N12, N16; R2 |
| P3-corrections | panelist 3 | flag run tuỳ chọn, CAS, stale toàn nhánh, auto-advance, `rigorCeiling` | bác hoặc thu hẹp; không tuyên bố đồng ý |
| P3-catalog-count | panelist 3 vs panelist 1, 2 | đóng băng sáu primitive vs catalog mở | N10 |
| N15-substrate | panelist 1 (và framing) | Store là substrate dự định, re-rank khoảng 65 với reservation và event trong một đoạn | hoãn, không bỏ; owner đã chọn hình append-sau-đoạn nếu F10 mở |
| N15-no-events-for-reservations | panelist 2 | reservation không bao giờ là event; không bao giờ re-rank | được nhận làm luật tách của F10 |
| N17-shape-A | producer vòng tập trung (khuyến nghị A); panelist 3 (hàng lease rank 15 là cơ chế duy nhất) | lease proposer đăng ký, `advance` ngắn cho mọi case, lời N17 "không bao giờ suy từ `advance`" giữ đúng | owner chọn C; A là điều kiện đảo ở mục 14 |
| N13-driver-vs-proposer | panelist 1, 3, synthesizer, critique | giữ "Playbook driver" | owner chọn "Playbook proposer" |
| R1-branch-record | panelist 1, 3 | bản ghi danh tính nhánh độc quyền riêng | không làm vòng này; trường kiểm toán; điều kiện đảo ở mục 14 |
| R1-aid-2 | panelist 1, 3 (giữ, phía host) vs panelist 2 (bỏ) | tra attempt id trong thứ tự chuẩn | chỉ là kiểm chéo phía host |
| R1-relay | panelist 2, 3 | relay ghi lồng về host | owner chọn từ chối; relay là F16 |

## 17. Lịch sử quyết định

### Shaper và planner dẫn chặng của mình; domain được phán lại trong thảo luận (2026-12-25)

- **Trạng thái:** Settled.
- **Người dẫn:** persona `shaper` và `planner` nạp `fgos-leading` như `lead`; skill `fgos-shaping` cũng dặn nạp nó.
- **Tay nghề tách khỏi vận hành:** trong `fgos-shaping`, mục *Leading the discussion* là cách dẫn một cuộc thảo luận; mục *Operating rules* là file, save, land. Cả hai vẫn ở một skill, không thêm file.
- **Domain:** domain lúc tiếp nhận là phán đoán đầu. Shaper được phán lại khi thảo luận lộ ra khác; chủ đề chạm hai domain thì nạp cả hai, mỗi quyết định §4 ghi domain, khối Hand-off ghi các domain.
- **Giới hạn:** field `domain` của dòng backlog không đổi được qua `backlog set`, nên domain phán lại chỉ nằm trong `DISCUSSION.md`; planner vẫn đọc `domain` của dòng.

### `coding/deliver` không còn mốc `approved`; lead được tự sửa việc nhỏ (owner 2026-12-25)

- **Mốc `approved` bỏ:** mốc, dòng `must` `consent-before-merge` và decision tại đó bị xoá; `closure` là `merged`, case
  đóng khi nhánh đã merge. **Vì sao:** lead land bằng `fgos land` và case đóng với lý do "plan done", nên mốc không bao
  giờ đạt; nó cũng trái luật plan `ready` chạy không cần owner. **Không đổi:** owner duyệt đích trước `ready`, và đồng ý
  của cửa land cho merge rủi ro cao. Thay vào chỗ owner đọc cây ghép: `fgos land --note` đặt ghi chú của lead vào thân
  commit land ([land/spec.md](../land/spec.md)).
- **Lead tự sửa việc nhỏ:** tối đa 20 dòng đổi trong một file, trong footprint của plan; vẫn qua test và review của
  model khác, không tự review (`core/agents/lead.yaml`, can_decide). Thay luật "lead không bao giờ sửa file của phase".
  **Sửa 2026-12-25 (owner):** head lead ghi được nhánh ghép của chính plan mình (PS-24 đã sửa, supervision spec), nên
  sửa nhỏ do lead tự làm ở đó; giới hạn 20 dòng, một file giữ cho đường thường. Việc `lane: fast` chạy theo workflow
  `coding/fix-fast`: lead làm, model khác review một lượt, kiểm, land; không worker, không case. `rigor` của head lấy
  từ thao tác mà runner tự làm (activity có `operation` mà không có `unit`), không có thì từ persona. `role` của thao
  tác là phần việc (`implementer`), không bao giờ là tên head.

### Giao kèo verify giữa harness và lệnh của dự án (2026-12-25)

- **Trạng thái:** Settled.
- **Harness đưa:** mọi lệnh verify (của unit, `unitVerify`, `verify`, cổng cuối) nhận `FGOS_VERIFY_BASE` (điểm rẽ nhánh khỏi trunk; rỗng khi git không trả lời được), `FGOS_VERIFY_CHANGED_FILES` (file liệt kê đường dẫn đã đổi, mỗi dòng một đường dẫn) và `FGOS_VERIFY_REPORT`.
- **Lệnh trả:** exit 0 là đạt; lệnh chạy test nối thêm dòng `{"testsRun": N}` vào report. Tổng bằng 0 hoặc report hỏng thì không bao giờ xanh. Lệnh không ghi gì vẫn xét theo exit code (lệnh cũ của dự án khác không bị phá).
- **Adapter:** `fgos coding test run` là một người dùng giao kèo: đếm Node qua cùng report mà runner của dự án ghi, đếm cargo qua dòng `test result:`; không chọn test hộ dự án khác ngoài Node và Cargo. Dự án không khai test nào bị từ chối `no-tests-declared`.
- **Kiến thức test của dự án:** cửa đã có là unit chỉ dẫn của dự án (`core/instructions/` hoặc `domains/<domain>/instructions/`) với `when: {sessionType: [worker]}`, biên dịch vào bộ luật của dự án; ASC ghép vào lời giao worker. Không thêm cửa mới.

### Unit check là config của dự án, persona là của activity (plan `261225-0948-coding-deliver-uses-the-design`, 2026-12-25)

- **Trạng thái:** Settled.
- **Unit check:** một unit không có `verify` riêng chạy `capabilities.<capability>.unitVerify`, không có thì `verify`. Cổng cuối vẫn chỉ chạy `verify` (RUL-WF-32, RUL-WF-35). Head không patch được `unitVerify`. Lý do: workflow ship cho mọi dự án, nên lệnh kiểm không nằm trong workflow; và lệnh do lead viết sẽ chạy ngoài cage của lead.
- **`workflow propose`:** với guide do một head role chạy (`runner.kind: role`), không đòi `verify` của mảnh và không in `--verify`.
- **Persona:** `unit.persona` của activity gắn vào ghế producer (unit tự khai persona thì giữ); ghế checker lấy persona của activity review của guide (`proof: review-verdict`), không lấy của producer. Ghi vào `unit.json` (`activityPersona`) để `--resume` giữ nguyên.
- **Khoá không ai đọc:** `workflow compile` (và `--check`) từ chối khoá lạ trong operation, activity và `unit` của activity; nạp file đã biên dịch không chặt hơn.

### Engine đọc bản biên dịch (owner 2026-12-23, chat)

- **Trạng thái:** Settled.
- **Quyết định:** nguồn là YAML, bản chạy và bản agent đọc là file biên dịch nằm trong repo cạnh nguồn, nên đưa một sửa đổi vào hiệu lực là compile rồi land, và mọi máy nhận qua git. Loại: bản riêng từng máy dưới `.fgos` (hai máy chạy hai workflow khác nhau). Một thay đổi nới lỏng cần `Approve` của owner. Thay thế phần đọc YAML lúc nạp của quyết định "Một catalog định nghĩa Workflow" bên dưới; thứ tự project trước, payload sau giữ nguyên (RUL-WF-45).

### Một catalog định nghĩa Workflow (owner 2026-11-09 18:17, quyết định 83 của kế hoạch HARDEN, AU-21 a)

- **Trạng thái:** Settled.
- **Quyết định:** "id này chỉ định nghĩa nào" do loader Workflow trả lời một lần, bằng `workflowCatalog({projectRoot})` (`src/workflow/loader.mjs` (retired; last at `3fda0e6433`)): định nghĩa của project trước, định nghĩa payload đang chạy sau, mỗi id ghi nguồn (`project` hoặc `payload`). Project được ghi đè id đã ship và thêm id mới. `fgos workflow start`, setup và doctor đọc cùng catalog đó; bộ đọc riêng của setup (payload thắng) bị xoá. Doctrine của domain vẫn chỉ nằm ở payload (quyết định 79 Q4).
- **Cái giá:** doctor giờ không qua một định nghĩa không nạp được (không đọc, không parse, không qua validate), kể cả khi cũ doctor bỏ qua; nó gọi tên file và nguồn.

### Đợt cuối T6 (owner 2026-11-08 21:00, quyết định 73) — thu nhỏ rồi đóng; settle thắng, dọn cả case, status cho mọi run

- **Trạng thái:** **Settled (owner 2026-11-08 21:00, «Thu nhỏ rồi đóng» và cả bốn ý tưởng của báo cáo đóng T6).** Record điều hành ở kế hoạch HARDEN (mục 73); T7 không mở trước khi T6 đóng.
- **Bối cảnh:** báo cáo đóng T6 đạt hành vi nhưng trượt kích thước (Node +10 so với ≤ −300, test +610 so với ≤ −200) và `projectCase` 181 dòng so với ngân sách 120.
- **Quyết định:** (a) đợt thu nhỏ không đổi hành vi: `projectCase` còn 61 dòng, các lý do giữ của prune thành một bảng, một fixture repo cho test workflow; (b) settle thắng (RUL-WF-37); (c) prune chỉ xoá Unit run của một case khi cả case đi (RUL-WF-40); (d) `status` hiện account của từng ghế cho mọi run (RUL-WF-39); (e) giữ lại Unit run của `fgos run` thường: đo trước trên máy owner bằng công thức đọc-chỉ trong hướng dẫn, rồi mới hỏi luật giữ; chưa có luật nào.
- **Cái giá và phần chấp nhận:** đợt này không mua lại ngân sách kích thước (số ròng sau đợt: Node +44, test +695, Rust +1); phần tăng của ledger và admission chờ cutover coding. Một lần xoá hỏng giữa chừng để lại run xoá dở (RUL-WF-40).
- **Đảo lại nếu:** số đo của owner cho thấy Unit run của `fgos run` thường chiếm phần lớn `.fgos/assignments` (mở một luật giữ riêng), hoặc cutover coding đổi nơi ledger và admission lớn lên.

### Làm cứng T6 (owner 2026-11-08, quyết định 71 của kế hoạch HARDEN; mở rộng bởi quyết định 72) — Workflow giữ hình Node, một bộ đọc, một cửa đường dẫn, các luật câu trả lời, cổng, resume, pin và dọn đã chốt

- **Trạng thái:** **Settled (owner 2026-11-08 09:34, «1a 2a 3a 4a 5b 6a 7a»; 11:37, «ok a» cho quyết định 72).** Record điều hành nằm ở kế hoạch HARDEN (`plans/261021-1118-harden-low-layers-bottom-up/plan.md`, mục 70–72); mục này là bản tóm tắt cho khu vực Workflow. Quyết định 70 giao tầng T6 (Workflow) cho vòng HARDEN.
- **Bối cảnh:** hội đồng bốn ghế đọc code của tầng (7 288 dòng Node, hai function trên 300 dòng, một đường merge thứ hai, `propose` 4,6 s, reservation của controller chết chặn case, `resume` không chạy lại được lỗi hạ tầng, một ledger đầy bằng chứng thô, không có cơ chế dọn) và chốt hình đích; owner duyệt hình đó và sáu câu hỏi.
- **Quyết định:**
  1. **(1a)** `fgos workflow gate` chỉ chạy `verify` khai cho capability; `--verify` và khoá `gate` của danh sách mảnh bị bỏ (RUL-WF-35).
  2. **(2a)** Bước `integrate` của Playbook bị xoá; merge chỉ ở approve door (RUL-WF-36, mục "Playbook không còn bước `integrate`" dưới đây).
  3. **(3a)** Pin account không bao giờ chuyển ghế sang pool khác; ghế không phục vụ được chạy không pin và `status` hiện account của từng ghế (RUL-WF-39). **Quyết định 72:** cùng luật cho `fgos run --account`; `--provider` chọn họ chạy, `--account` chọn login trả tiền.
  4. **(4a)** `resume` mở lại step hỏng vì hạ tầng như một Unit mới qua admission; phán quyết là cuối và bị từ chối theo tên; không thêm retry tự động (RUL-WF-38). Doctrine `core/skills/fgos-workflow/` mục "Adapt" nói đúng luật này.
  5. **(5b)** `fgos workflow prune --older-than <N>d` (dry run mặc định, `--apply` xoá) và dọn khi case đóng, theo các luật an toàn của RUL-WF-40.
  6. **(6a)** Hình đích mục 9 được duyệt nguyên văn, không thêm gì khác; **(7a)** máy fg-server2 tự land từng phần khi cổng land xanh; máy owner và fg-server nhận một hướng dẫn tiếng Việt.
- **Sự thật đã chốt kèm theo:** một bộ đọc case (`readCaseProjection`), một cửa đường dẫn run (`case-run-paths`, ở `src/runner/execution/` (deleted after e7cb13c089) vì test A4 cấm Execution Core import `workflow/`), một đường ghi bền, một bộ so glob (bộ cũ của proposal coi `?` là ký tự đại diện), một nơi kiểm hình dạng mảnh; bộ gom inbox kiểm cùng luật với verb `answer`; reservation không còn là file; `unit.account-unpinned` và bằng chứng thô trong `unit.complete` bị bỏ; đổi pattern trong case do admission quyết (RUL-WF-41).
- **Giới hạn nói thẳng (không đóng ở đây):** tiến trình không bị giam của chính user OS của owner vẫn có thể trả lời ở độ sâu 0 hoặc ghi thư mục case (RUL-WF-34). Kênh đóng được là hook phía host của kế hoạch cổng hai tầng (owner 55/56).
- **Cái giá:** Node không giảm như dự tính (xem báo cáo đóng T6) và vài ngân sách mục 9 chưa đạt; không có cái nào đổi hành vi đã chốt.
- **Đảo lại nếu:** cutover coding (`wf-coding-cutover`) hoặc một channel xác thực owner đổi nơi các luật câu trả lời được thi hành.

### D-ADR0074 (catalog pattern trong config; mức hợp tác chủ yếu qua params) — một catalog duy nhất cho run, unit workflow và doctor

- **Trạng thái:** **Settled (owner 2026-10-23 và 2026-10-24).** Record chính thức ở "Lịch sử quyết định" của [runner decisions](../runner/decisions/h-36d872fbb0e5.md); mục này là bản tóm tắt cho khu vực Workflow.
- **Quyết định:** mức hợp tác của một unit chủ yếu là `params` của một pattern; tên pattern mới chỉ cho một lời hứa khác (RUL-WF-29). Project chỉnh cận và mặc định qua config, agent xin kèm lý do, Core giải một lần và ghim; MUST và bất biến không ghi đè được. Bộ từ vựng loop, pattern, params, request, baseline, pin ở mục 2.2.

### D-ADR0073 (bộ từ workflow / case / unit / pattern / run) — một chữ cho một tầng; supersede phần thuật ngữ "guide" của D-ADR0070 (workflow guide + admission ledger)

[valid_from:: 2026-10-24T05:48:26.190Z]

- **Trạng thái:** **Settled (owner 2026-10-24 12:45, "ok giữ case, chốt bộ từ đi em").**
- **Bối cảnh:** chữ "pattern" đang gọi cả cơ chế trong code (`solo`, `reviewed`, `panel`, `debate`) lẫn bộ params có tên (`code-change`, `consult`, gọi là preset); chữ "workflow" gọi component, file định nghĩa và một lần chạy; chữ "run" gọi ba tầng (`wf-run-…` là case, `unit-run-…` là unit, `runs/NN` là một ghế chạy một lần, mà Run Supervisor lại gọi là "attempt"); chữ "guide" trùng nghĩa thường ngày (tài liệu hướng dẫn). Owner thấy lẫn trong lúc thiết kế "mức độ áp pattern" ([spec nháp](../../../plans/261023-1619-collaboration-degree-spec/spec-draft.md)).
- **Quyết định:**
  1. **workflow** = file định nghĩa có phiên bản (thay chữ "guide"); **playbook** = workflow mà mọi điểm rẽ đều listed-routes-only; workflow do conductor lái (ví dụ `coding/feature`) là loại còn lại. "Workflow" (viết hoa) vẫn là tên component.
  2. **case** = một bản chạy của một workflow, có sổ, mốc, khung, consent, worktree và việc đóng của riêng nó; unit giao vào case phải qua admission của case. Giữ khái niệm vì một workflow chạy nhiều lần đồng thời và unit có thể đứng ngoài case.
  3. **unit** = một việc giao cho cửa chạy, trong case hoặc đứng một mình.
  4. **loop** = bốn cơ chế trong code; **pattern** = loop + params mặc định + bất biến + lời hứa (là "preset" hôm nay); **params** = chỉnh cho một lần chạy; **seat** = một vai trong pattern.
  5. **run** (danh từ) = một ghế chạy một lần; không dùng cho case hay unit. Bỏ chữ "attempt".
  6. **Lệnh giữ nguyên:** `fgos run` (động từ: chạy một unit, unit có một hoặc nhiều run); `fgos workflow start` mở một case của workflow được gọi tên, `status|answer|resume|close` thao tác trên case.
- **Hình thức:** đổi tên trong văn bản spec diễn ra khi nhập spec "mức độ áp pattern" vào `workflow.md` và `runner.md`; đổi tên loop/pattern trong code thuộc Phần A của spec đó; đổi id và thư mục (`wf-run-…`→`case-…`, `.fgos/workflow-runs/`→`.fgos/cases/`, `unit-run-…`→`unit-…`, "attempt"→"run" trong Run Supervisor) thuộc backlog `wf-physical-rename`, có migration.
- **Đảo lại nếu:** một tầng mới xuất hiện mà bộ từ này không gọi tên được mà không dùng một chữ cho hai tầng.

### D-ADR0070 (workflow guide + admission ledger) — Workflow là guide + ledger admission; agent chọn thứ tự; supersede một phần 0048 §2 và 0049 §4

[valid_from:: 2026-10-19T05:38:16.178Z]

- **Trạng thái:** **Settled (owner 2026-10-19 12:32, "duyệt spec").** Record chính thức ở "Lịch sử quyết định" của [runner decisions](../runner/decisions/h-36d872fbb0e5.md); mục này là bản tóm tắt trong spec khu vực.
- **Bối cảnh:** 0049 đóng authority sprawl bằng cách để Workflow runner vừa giữ bản ghi vừa *quyết thứ tự*. Phần thứ hai lấy phán đoán về thứ tự khỏi agent, trái với tầm nhìn "trong mềm, ngoài cứng" (2026-09-05) và hướng owner 2026-10-18. Bằng chứng: `coding/feature` chưa từng chạy trên runner; mọi run đã lưu là playbook; chuỗi lead 6.4 cho thấy luật chỉ-văn-xuôi bị bỏ qua ba lần, còn luật máy giữ được.
- **Quyết định:**
  1. **0048 §2** ("driver không tự lập lịch, giao trọn cho Workflow runner") **thành:** agent đề xuất, Workflow case admit và ghi. Driver vẫn không tự merge, không tự cưỡng chế; nó chọn route.
  2. **0049 §4** ("Workflow runner là sequencer duy nhất") **thành:** Workflow là authority duy nhất cho **admission và bản ghi tiến độ**, không phải bên chọn thứ tự. Chữ "sequencer" bị thu hồi.
  3. **Giữ nguyên:** 0048 §3 (consent cần `--approve`); 0049 §1–3 (Work không có stage, Workflow không cần Work, A4).
  4. Mô hình RUL-WF-1 … RUL-WF-28 và các mặc định N1–N17 dưới đây.
- **Hình thức:** record D-ADR0070 (workflow guide + admission ledger) trong "Lịch sử quyết định" của runner.md; 0048/0049 không bị sửa tại chỗ, chỉ mang một dòng trỏ tới D-ADR0070 (workflow guide + admission ledger).

### Các mặc định có tên

| Id | Mặc định | Trạng thái |
|---|---|---|
| N1 | ràng buộc authority fail-closed trên dispatch ghi file trong constrained case (RUL-WF-11) | **owner 2026-10-19** (08:46) |
| N2 | subject = tập artifact được khai | hội đồng; settled cùng quyết định mục 17 |
| N3 | playbook = guide listed-routes-only + tự đề xuất SHOULD duy nhất; không scheduler thứ hai | hội đồng; settled cùng quyết định mục 17 |
| N4 | độc lập trên ledger; đóng gói bắt buộc khi là cách mã hoá duy nhất | hội đồng; settled cùng quyết định mục 17 |
| N5 | hiệu ứng ngoài: unenforced hoặc người đánh giá | hội đồng; settled cùng quyết định mục 17 |
| N6 | reserve-then-release dưới `advance` cho conductor case; không CAS | hội đồng; settled cùng quyết định mục 17; thu hẹp cho playbook case bởi N17 |
| N7 | `rigorFloor`, không `rigorCeiling` | hội đồng; settled cùng quyết định mục 17 |
| N8 | case không có Work là một Workflow run, dùng `advance`; không khoá thứ ba | hội đồng; settled cùng quyết định mục 17 |
| N9 | `listedRoutesOnly` là cờ có authority trên decision point | hội đồng; settled cùng quyết định mục 17 |
| N10 | catalog đóng sáu primitive khởi đầu; guard nền tảng tham chiếu | hội đồng; settled cùng quyết định mục 17 |
| N11 | projection không loại đường đề xuất unlisted | hội đồng; settled cùng quyết định mục 17 |
| N12 | Work tuỳ chọn; FSM coding giữ tới cutover | hội đồng; settled cùng quyết định mục 17 |
| N13 | từ vựng mục 2.1; "runner" đứng một mình không gọi tên gì; **"Playbook proposer"** | tên proposer: **owner 2026-10-19** (12:20); phần còn lại: hội đồng; settled cùng quyết định mục 17 |
| N14 | predicate admission, projection và phần cài port ở Node, tầng infra hoặc thấp hơn; Playbook proposer và cửa ở use-case; AdmissionPort do Execution Core sở hữu; nền Rust bên dưới. (Sửa câu tóm tắt N14 của gói reopen, vốn xếp proposer vào infra hoặc thấp hơn; vị trí của §5.3 bản nháp trước vốn đã đúng.) | hội đồng; settled cùng quyết định mục 17 |
| N15 / F10 | ledger giữ JSONL làm cứng tại chỗ; Event Store không thuộc cutover này; nếu F10 mở: append sau đoạn, không re-rank, reservation/binding không thành event | **owner 2026-10-19** (12:20) |
| N16 | `feature.yaml` giữ phần lifecycle tới cutover, thêm phần guide, chỉ xoá trường runner chết | hội đồng; settled cùng quyết định mục 17 |
| N17 | Shape C: proposer giữ `advance` suốt đời cho playbook case; conductor case giữ theo từng admission; thu hẹp N6/§5.4/§7.4 công khai | **owner 2026-10-19** (12:20) |
| R1 | giao thức ngữ cảnh RUL-WF-11; ghi lồng từ worker bị giam bị từ chối theo tên, không relay | từ chối: **owner 2026-10-19** (12:20); phần còn lại: hội đồng; settled cùng quyết định mục 17 |
| S1 | N1 chỉ ràng hai cửa; ghi trong phiên ngoài ledger; hook là F15 | **owner 2026-10-19** (12:20) |
| Ý tưởng tính năng | F1–F7, F9, F11, F12 chọn (lõi của cutover); F13 sau khi lõi land; F8, F14, F15, F16 hoãn với điều kiện mở ở mục 14; F10 không thuộc cutover này | **owner 2026-10-19** (12:35, "đồng ý, chọn theo đề xuất") |

### Playbook không còn bước `integrate` (owner 2026-11-08, quyết định 71 mục 2a)

Playbook không có cửa merge thứ hai vào trunk: loại step `kind: integrate` và trường `target` bị xoá, một định nghĩa khai chúng bị từ chối theo tên lúc nạp (lời từ chối chỉ tới approve door). Nhánh của unit ghi chỉ vào trunk qua approve door (coding) hoặc `landRunnerItem` (proof tiêu thụ không-coding: `test/git/e2e-consumer-noncoding.test.mjs`). Dọn worktree sau run vẫn coi unit pass là đã giao khi nhánh của nó nằm trong trunk (`origin/HEAD`, không có thì nhánh đang checkout). Kind `integrate` của *activity guide* (`deliver.yaml`, trước là `feature.yaml`) không đổi. Ledger cũ có sự kiện step integrate vẫn fold và in.

### D-ADR0076 (Work is the surface) — Work chỉ là lớp surface; Workflow và Execution là engine

- **Trạng thái:** **Settled (owner 2026-11-16).** Record chính thức ở "Lịch sử quyết định" của [runner decisions](../runner/decisions/h-36d872fbb0e5.md); mục này là bản tóm tắt cho khu vực Workflow.
- **Quyết định:** Work là lớp surface (view, projection): nơi người tiếp xúc, phản hồi và trung chuyển thông tin giữa người và engine. Workflow và Execution là engine; thứ tự, admission, bản ghi tiến độ, claim, slot và settlement thuộc phía engine. Hai bên nối bằng một contract hoặc adapter, phụ thuộc đi từ Work xuống engine. Thứ tự việc: hoàn tất Workflow trước, rồi mới thiết kế UX của Work, ánh xạ và tuỳ biến được cho mọi loại business workflow.
- **Chưa quyết:** claim/return, slot, settlement chuyển về đâu; hình dạng contract; cách cắt các import từ runner sang kho Work. Mỗi điều cần record riêng.
- **Hệ quả cho spec này:** dòng "Work là engine, hoặc Work chỉ là projection" ở mục 1.1 không còn ở cột "Không khoá"; 0049 §1–3 giữ nguyên.

### Kế hoạch orchestration-skeleton (keeper), tích hợp 2026-11-27

- **Nguồn bản ghi từ domain (hàng "How domains hand records to the keeper" của "Decided here"):** keeper không đọc ledger case. Mỗi domain đăng ký một nguồn trong `watcher.schedulingSources` (cùng khuôn với `watcher.definitions`); Plans là nguồn Rust native trên portfolio reader, workflow case là verb `fgos workflow records --json` trên projection case sẵn có (RUL-WF-42). Questions không là nguồn bản ghi mà trả `waitingOn: person`. Lý do: giữ keeper không phụ thuộc domain (domain-agnostic) và dùng lại cửa đọc của từng domain, không có parser thứ hai của ledger case (nguyên tắc thiết kế 1).
- **Trần vòng lặp (trần lặp nằm ở `needs.maxRounds`):** domain khai từ khung case (`frame.dispatches`); keeper đếm số lần nó tự start cho (`item`, `step`) và nêu "cần phán đoán" khi chạm trần.
- **Work projector:** không xây (Work là lịch sử đóng băng, work-data-model).

### D-ADR0092 — Workflow moves to Rust in its own crate; N14 superseded (2026-12-15)

- **Status:** Settled from evidence in plan `261124-1026-harden-next-round` (phase 3a), by the decision record that
  replaces the HARDEN council (owner instruction 2026-12-14: decide inside the approved zero-Node goal). No owner
  question: the goal is fixed and N14 names its own trigger.
- **Decision:** (1) N14 ("admission, projection and the Playbook proposer stay Node", §5.6, §12 "Không đề xuất",
  §14) is superseded: its review trigger, "the Execution Core door moves to Rust", fired with S6a. (2) Workflow is
  ported into a new crate `packages/workflow/rust` (`fgos-workflow`), a path of the existing `workflow` component,
  not a new component. It sits above `fgos-execution` (T5 must not import T6, `packages/execution/rust/src/admission/mod.rs`)
  and below the host wiring, which injects the native admission port into the engine; the Rust-to-Node admission
  peer (`src/workflow/admission-peer.mjs` (retired; last at `a482fdae7f`), `engine/src/unit_run/peer.rs`) goes with that port. (3) Human consent in
  admission and in the projection is ported as it is, into `admission/consent.rs` and the projection fold, for the
  gate door plan (`261030-1029-harden-gate-door-two-levels`) to edit there; this record moves no consent rule.
  (4) `fgos workflow operations` is deleted with the start and resume port (no skill or domain calls it). (5) The
  ledger, bindings, reservations and route-event files stay byte-compatible both ways, and the Node and Rust ledger
  writers never run side by side across a land (the write side lands as one change).
- **Evidence:** `plans/261124-1026-harden-next-round/reports/phase-00-inventory-t6.md` §0 (no Rust Workflow code,
  four bridges, the kernel trio Work still imports), §4 S0, §5.1 Q1–Q2, §5.3 (the gate plan's consent lines);
  `reports/phase-00-recount.md` §6 D-R5, D-R6, D-R15.
- **Cost:** about 1,170 Node lines of the definition kernel stay as named T7 debt until Work's lifecycle stops
  importing them; the crate starts as a skeleton and grows one module per job as the Node files go.

### Nối workflow bằng artifact đã khai (ds-mjoeii6rtx DB1-DB5, DB7; plan `261205-1429-workflow-chaining-by-declared-artifacts`, 2026-12-17)

- **DB1:** một workflow khai `input` (artifact, status, root stage), `output` và `runner`; kernel kiểm chúng.
- **DB2:** `coding/feature` và `coding/bugfix` được thay bằng sáu chặng ngắn (`discover`, `shape`, `plan`, `deliver`,
  `retro`, `cleanup`); `deliver` giữ toàn bộ conductor guide vì `fgos workflow propose` cần judge, validate và implement.
- **DB3:** chặng kế tiếp do bảng `workflowFor` của domain chọn, không do workflow tự gọi tên chặng sau.
- **DB4, DB5:** seam trong projection chọn chặng kế, dừng item ở `ceiling` (hiện ở `stoppedAtCeiling`, không bản ghi,
  không câu hỏi); không dòng route sau một chặng là bản ghi phán xét.
- **DB7:** biến thể theo workType nằm trong `variants` của decision và phần đầu, không thành file riêng.
- Lệch có chủ ý so với plan: runner `case` ra bản ghi phán xét (chưa có case để `fgos run --case`); seam chỉ được nạp
  hai lượt bàn giao của cut 1; "dừng ở ceiling" hiện trên câu trả lời của seam, không trên hiển thị work-item.
- Cut 1 (DB6) ghi ở [supervision spec](../supervision/spec.md); DB8 và cuts 2-3 ở [work-state spec](../work-state/spec.md).

### Seam khởi discovery (plan `261222-1720-keeper-opens-the-discover-case`, 2026-12-22)

- **Vì sao:** 298 bản ghi `coding/discover` bị giữ (`case-runner:coding/discover`) vì không cửa nào mở case cho một item.
- **Quyết:** runner `case` có `maxRounds` là chặng keeper được khởi; luật này là dữ liệu, nên `retro` và `cleanup` (không
  khai `maxRounds`) vẫn giữ. Khung của `coding/discover` nêu số cụ thể (`dispatches: 12`, `rigorFloor: low`) vì không ai
  duyệt nó.

### Players plan: takeover check, proposal intent, one harness for leads (plan `261125-1125-orchestration-skeleton-players`, 2026-12-18)

- **Why:** discussion `ds-yb4uz2p6hz` §4 (owner-settled 2026-11-21): a plan, whoever wrote it, follows only the general contract; mapping into guides and patterns happens at execution, approved once as a frame; the lead runs no writing phase outside a case. `p-f367pplkhu` asked that a foreign plan's broken contract be named when it is taken over.
- **Decided:** (a) `propose` asks the covering pack's plan check (one plan reader, the coding pack; no new digest) and refuses `plan-contract-broken` (§7.8). (b) The frame's intended outcome and non-goals, which §2.2 defines it to hold, come from the plan's Outcome and Non-goals sections through the same check, as `intent`. (c) A confined lead's writing `run` with no case is refused by the head relay (`lead-run-outside-case`, [run-supervisor spec](../run-supervisor/spec.md) §16), and the lead holds `workflow propose`, `workflow status`, `workflow start` and `workflow gate` (owner grant `q-x6m4ptz4po`, 2026-12-18), so `fgos-cook` is no longer the only conductor that opens cases.
- **Accepted remainder:** the lead never forwards `--verify` (a shell command would run outside the head's cage); cases do not travel with a claim advanced to another machine.

### Work-layer guards the Node runner had (plan `261217-0805-work-layer-lost-guards`, owner 2026-12-17)

- **Why:** the harvest of the workflow-chaining plan
  (`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md`, "Ideas for the owner")
  found three guards the Node runner held and the Rust cutover dropped without a decision; the owner chose all three.
- **Decided:** (a) a review or validate verdict without its evidence shape is no receipt (RUL-WF-43), checked at the
  case port's settle beside the `verify-receipt` rule, with the Node rules reused, not a second checker; (b) a
  validate verdict is pinned to the digest of the plan it judged (RUL-WF-44); (c) worker-discovered work is captured
  again at the settle step of a run (RUL45 (worker-discovered work reports), [runner subcomponent spec](../runner/subcomponents/h-6979005beaf7/spec.md)).
- **Accepted remainder:** the check is shape only (a ref is not resolved against a branch). The coding
  `plan` and `deliver` workflows name the check as MUST rows on `verify-receipt` (`validate-report-shape`,
  `review-cites-diff-and-verify`).

### D-ADR0097 — A review answers with a finding table; only an open P0 or P1 blocks (plan `261218-1502-review-findings-and-red-origin`, row `p-fitrhijwu5`, 2026-12-18)

- **Why:** any `findings` verdict counted as failed whatever the finding was, so a nit blocked a merge the same way
  a defect did; and `review-item` promised `verdict: APPROVED | REJECT`, a key no code read, while the runner acts
  on the claim's `assessment.verdict`.
- **Decided:** (a) one verdict vocabulary: `review-item` and the assignment prompt name `assessment.verdict`
  (`pass | findings`) and the finding table; `APPROVED | REJECT` is retired with no mapping layer. (b) the finding
  table is a claim key that the existing RUL-WF-43 shape check (`review_gaps`) reads; it adds no checker, guard or
  receipt field. (c) blocking stays the reviewer's verdict, kept consistent with the table by the check. (d) this
  record extends RUL-WF-43. The plan's other half, the origin of each red check of the closing gate, is written under
  this id in the [run-supervisor spec](../run-supervisor/spec.md) by its own phase, after owner question
  `q-qmfoj45uwe`.
- **Accepted remainder:** a live reviewer that still writes `findings` for a nit gets a named gap instead of a
  plain block (the same outcome, now with the fix named); history documents that quote `APPROVED` keep it.

### A case step's record names its driver or its failure (plan `261222-1351-keeper-holds-driven-and-failed-cases`, 2026-12-22)

- **Rows:** `p-7ow6cecyge`, `p-4oqzqvx4nl`, `p-vpaiwcp6fh`, `p-xqje7x5kg3`, `p-urjgorvo2f`, `p-5qreqhts4k`.
- **Cause:** `records_of_case` filled `needs` only from a capability. A step that names a role and no capability (the
  steps of `coding/deliver`) became a record with neither `needs` nor `hold`, which the keeper raised as
  `needs-missing`, for plans done, withdrawn or driven by a live lead. A Playbook step with a capability was started by
  the keeper, although admission refuses that start (`playbook-case-admits-via-proposer-only`); on a failed run each
  refused start used one round until `round-cap`. (`p-5qreqhts4k`'s raise was already fixed by `ac9c471ae5`.)
- **Decided:** RUL-WF-42 holds such a step and names why: `case-failed:<outcome>`, `case-driver:proposer` or
  `case-driver:conductor`. It reuses the record's `hold` field; no new field or event kind, and no link from a case to
  its plan. **A failed run raises no event**: the session that opened it reads the failure from `fgos workflow status`.
  A gate with only prose on a run that has not failed still raises, because a waiting gate is a real reason.

### Keeper không chen vào case đang có người điều phối (owner 2026-12-26)

- **Cause:** bước conductor bind một capability mang `needs`, nên keeper tự giao `check-plan` và `review-item` song song với
  lead: giao soát khi chưa có code, giao lại lượt vừa `blocked`, và đốt hết số lượt đã duyệt của case
  (`p-lhy2h66e5n`, `p-vnxp2iq4k3`).
- **Decided:** đã có lead thì không ai khác giao. RUL-WF-42 bỏ nhánh `needs` của activity; keeper chỉ còn start lead,
  planner và discovery. Cái giá: lead quên giao soát hay kiểm lại thì không ai làm hộ.

## 18. Pointers

- Ranh giới component: [../component-boundary.md](../component-boundary.md) (hàng Workflow, Work Lifecycle, Execution Core, Holder-lock — bản sửa nháp đi cùng spec này).
- Spec chủ hiện hành của Workflow và Execution Core: [runner decisions](../runner/decisions/h-36d872fbb0e5.md) (0047, 0048, 0049, RUL84 (one write-scope matcher), RUL89 (workflow start --units), RUL94 (a Work driver step runs as a Unit), RUL95 (dispatch takes generic inputs only)).
- Lifecycle Work và tail phổ quát: [spec.md](../work-state/spec.md) (0027).
- Luật nền: [../platform-foundations.md](../platform-foundations.md) (L1, L3, L5, L9, L10).
- Holder-lock: [../holder-lock/spec.md](../holder-lock/spec.md); Store: [../store/spec.md](../store/spec.md); Run Supervisor: [../run-supervisor/spec.md](../run-supervisor/spec.md); Session Identity: [../identity/spec.md](../identity/spec.md).
- Cửa vào của conductor (mục 7.8, RUL-WF-30 đến RUL-WF-33): `packages/workflow/rust/src/propose/` (`fgos workflow propose`, host wiring `apps/fgos/src/wiring/workflow.rs`), `src/workflow/case-start.mjs` (retired; last at `3fda0e6433`), `case-inherit.mjs`, `case-gate.mjs`, bảng loại mảnh `domains/coding/slice-kinds.yaml`, hợp đồng guide `domains/coding/workflows/deliver.yaml`; phía skill: [`fgos-cook`](../../../core/skills/fgos-cook/SKILL.md).
- Test phải giữ xanh: `test/architecture.test.mjs` (khối cấm import `workflow/` từ execution/dispatch), `test/state/domain-registry-compiled.test.mjs` (deleted after e7cb13c089) (cô lập kernel).
- Code hiện tại (tham khảo, không khoá): `src/workflow/` (deleted after e7cb13c089) (Guide: `guide-schema.mjs`, `definition.mjs`, `steps.mjs`, `loader.mjs`, `checked.mjs`, `ref-digests.mjs`; Case ledger: `store.mjs`, `case-projection.mjs`, `case-runtime.mjs`, `case-lock.mjs`, `case-frame.mjs`, `case-close.mjs`; Admission: `case-admission.mjs`, `case-admission-port.mjs`, `case-bindings.mjs`, `case-gate.mjs`; Playbook runner: `runner.mjs`, `unit-handoff.mjs`, `units-source.mjs`, `seats.mjs`), `src/runner/execution/` (`run.mjs`, `unit.mjs`, `bind.mjs`, `patterns/`, `case-run-paths.mjs`), `src/runner/dispatch/` (`adapters.mjs`, `cwd-lock.mjs`, `assignment-runner.mjs`, `confinement/`), `domains/council/workflows/*.yaml`, `core/workflows/*.yaml` (cấp dự án), `domains/coding/workflows/{discover,shape,plan,deliver,retro,cleanup}.yaml`, `domains/marketing/workflows/content-publish.yaml`, `core/skills/fgos-workflow/`.
- Báo cáo: `plans/reports/brief-261018-2235-agent-workflow-model-owner-direction.md`, `plans/reports/research-261018-2239-workflow-design-intent-and-current-state.md`, `plans/reports/review-261019-0930-agent-workflow-model-ba-spec.md`, `.fgos/assignments/unit-run-1792368757620-6e4020ea/` (settled), `.fgos/assignments/unit-run-1792374387809-85a2ae93/` (reopen), `.fgos/assignments/unit-run-1792383001628-8dbde4b4/` (vòng tập trung).

### Lệnh cổng cuối khai trên activity integrate (owner 2026-12-25, row `p-bii76twi4s`)

- **Trạng thái:** **Settled (owner 2026-12-25, chọn A).** Thay phần "lệnh là `capabilities.<capability>.verify` cho `--capability`" của RUL-WF-32 và RUL-WF-35, và điểm (1a) của quyết định 71 (làm cứng T6).
- **Quyết định:** lệnh cổng cuối là `verify` khai trên activity `integrate` của workflow, chỉ đọc từ định nghĩa đã đăng ký, không bao giờ từ worktree của nhánh. Đường capability và nghĩa của `--capability` cho cổng bị xoá (L10).
- **Vì sao:** capability là tín hiệu định tuyến (ghế nào làm), còn cổng chứng minh cây đã ghép, là việc của activity `integrate`; người gọi phải truyền `--capability` chỉ để chọn lệnh, và lõi `propose` gắn cứng `code:implement` cho mọi domain.
- **Hệ quả:** `coding/deliver` khai `fgos coding verify`, nên cổng của một dự án chạy `verify.checks` của dự án đó (hoặc thang kiểm mặc định của toolchain), không còn chạy `capabilities.code:implement.verify`; dự án trước đây chỉ khai `verify` của capability phải khai `verify.checks`. `fgos coding verify` đòi worktree sạch: runner đã commit `writes` của mỗi mảnh.
- **Đảo lại nếu:** owner muốn cổng cuối chạy lệnh khác kiểm trước land; khi đó ghi đè `verify` của activity trong workflow của dự án.

### Persona khai trên activity (owner 2026-12-25)

- **Quyết định:** mỗi activity chạy bằng worker khai `unit.persona`; activity review (`proof: review-verdict`) khai thêm `unit.seatPersonas: { <ghế>: <persona> }` cho ghế kiểm cần góc đứng riêng (ghế `red-team` mang persona `red-team`). Ghế được gọi tên lấy persona đó trước persona chung của bên kiểm. Persona mới: `investigator` (chứng minh nguyên nhân, không sửa) và `red-team` (tìm cách làm hỏng), đều trong `core/agents` và không mang skill của domain nào.
- **Vì sao:** skill và task-spec nói làm gì, không nói đứng ở góc nào và được quyết gì; không khai thì mọi ghế kiểm cùng một góc.
- **Cập nhật:** `coding/deliver` không còn mốc duyệt cây ghép; task-spec `approve-merge` không còn người dùng và đã xoá. Bảng Collaboration rời khỏi mọi task-spec: ai gọi ai, lúc nào là việc của workflow (activity, decision) hoặc của skill khi không có workflow.
- **Compile kiểm thêm (owner 2026-12-25):** ngoài tên không tồn tại, `workflow compile` từ chối thứ khai ra mà không gì dùng được (operation không activity nào gọi tên; `seatPersonas` ngoài activity review; persona trên activity integrate) và milestone trong `closure` không tới được. `coding/deliver` khai thêm activity `land`: `merged` trước đó không activity nào sinh ra.
