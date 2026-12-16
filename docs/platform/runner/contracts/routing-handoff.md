# Routing Handoff Contract — fgos-runner

```txt
Document type: Contract
Audience: Maintainer, implementer, agent
Purpose: Define the stated scope and preserve its source provenance and limits
Design status: Accepted at atomic cutover
Version: CTR006/v1
Implementation: The trust boundary is enforced by the legality and mutating gates in `packages/execution/engine/src/assignment_runner/legality.rs`; the rest of the source text is retained history, not certified
Provenance: docs/routing-handoff-contract.md at 947dc310396071a4d530216d5c06d05993d63bf5
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The document scope stated above; source implementation limits remain explicit
Use this when: Reading the scope, contracts and implementation limits stated here
Do not use this for: Standalone implemented-behavior proof or claims outside the stated scope
Last reviewed: 2026-10-14
Related:
- Source coordinate (provenance only; not a reader destination): `docs/routing-handoff-contract.md` at `947dc310396071a4d530216d5c06d05993d63bf5`
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

Contract chuyển việc **agent ↔ agent trong chain** cho vòng lặp runner (Phase
2, epic E3). Theo luật routing-theo-audience (`docs/platform/platform-foundations.md`
L4, D-ID `14ebeea9`): agent↔agent trong chain dùng **prose-handoff tường
minh**, không JSON contract — LLM đọc prose tốt hơn parse JSON. Tài liệu này
là bản chốt bằng văn xuôi của contract đó cho runner cụ thể; không phải code
runtime mới (chỉ prose + bảng).

## Khung prompt 4 phần

Mỗi lần dispatch, runner dựng prompt cho worker từ đúng bốn phần cố định
(nguồn: `src/runner/work-compat.mjs` (deleted in c59e306753)'s `buildPrompt`, per D3) — thứ tự và tiêu
đề là contract, test đã pin sự hiện diện của cả bốn:

1. **Goal** — tiêu đề + kind của work item, lấy nguyên từ item, không diễn
   giải thêm.
2. **Worktree boundary** — worker chạy trên một worktree/nhánh cô lập riêng
   cho đúng item này (per D4); ở lại trong checkout đó, không chạm working
   tree chính, nhánh khác, hay worktree khác.
3. **Expected proof** — câu lệnh `verify` của chính item, nói rõ: runner tự
   chạy lại câu lệnh này sau khi worker xong (goal-check, per D3) — báo cáo
   của worker không bao giờ được tin một mình.
4. **Constraints** — cấm gọi `fgos` hoặc ghi `.fgos/` trực tiếp (runner là
   người ghi duy nhất trong vòng dispatch, per D3); commit trên nhánh của
   mình và báo cáo; không merge/push/tự duyệt việc của mình.

## Bảng entry-router

Route theo audience (L4): skill/agent forgent tương lai muốn tham gia chain
runner đọc bảng này để biết vào từ đâu — không có một điểm vào toàn cục.

| Vai trò tương lai | Đọc gì trước | Vào ở đâu | Không được làm |
|---|---|---|---|
| Skill khởi tạo backlog (đề xuất work item mới) | `docs/platform/work-state/spec.md#3-work-item-data-dictionary` (schema work) | `fgos add` (retired before 468c61e7a6) — CLI, một cửa ghi | Không tự ghi nhật ký sự kiện (Event Store) |
| Skill giám sát vòng runner (dashboard/report) | `fgos list` (retired before 468c61e7a6) / `fgos ready` (đọc, không ghi, per request-class D1) | Đọc `state.json` hoặc gọi `ready` | Không suy luận frontier bằng danh sách tay — luôn derive (RUL5 (platform-foundations)) |
| Skill duyệt đề xuất (review `proposed` → `done`) | Nhánh `fgw/<id>` + báo cáo worker | `fgos move <id> --to done --expect proposed` (retired before 468c61e7a6) | Không tự động merge khi review chưa chạy (per D4 — người/vòng review quyết) |
| Worker kế tiếp trong chain con (agent nối tiếp) | Chính work item đã dispatch (title/kind/refs/verify) | Nhận đúng bốn phần prompt ở trên, không phần nào khác | Không tự gọi `fgos`; không giả định trạng thái ngoài những gì prompt nói |
| Executor mới (đổi agent CLI, ví dụ `codex exec`) | config `runner` section (`fgos config explain runner.executor`) — `executor.command`/`args`, template `{prompt}`/`{model}` | Sửa config, không sửa `dispatch.mjs` | Không nối chuỗi prompt vào một lệnh shell (luôn argv, `shell: false`) |

## Câu handoff chuẩn

Mọi bước trong chain (runner → worker → review) khép lại bằng đúng một câu,
không paraphrase:

> "Việc `<id>` đã đề xuất trên nhánh `<fgw/id>` với goal-check tự chạy —
> chưa phải xong; cần duyệt/merge (per D4) mới thành `done`."

Khi từ chối (`proposed → todo`), câu tương ứng:

> "Việc `<id>` bị từ chối, lý do `<reason>`; quay lại `todo`, sẽ vào lại
> frontier trừ khi chạm anti-loop max-visits."

## Handoff khi một head ngủ

Một head ngủ (`session stop --reason sleep`) ghi đúng một handoff với lý do `sleep` (`rotate: "sleep"`) trước khi dừng; handoff đó là thứ bản thay thế đọc khi mở mới. Lý do `sleep` là lý do duy nhất của đường này: không có lý do `yield` (yield khẩn không được giao, một lead nhường chỗ không giải phóng lane). Một handoff phối hợp (`coordination-handoff`) vẫn là một sự kiện trên hàng đợi giám sát do supervisor xử lý, không phải đóng một bản ghi rồi mở bản ghi kế tiếp. Chi tiết: [session-host/spec.md](../../session-host/spec.md) mục 8.10 và [supervision/spec.md](../../supervision/spec.md).

## Ranh giới tin cậy

Bất biến môi trường: mỗi agent khởi đầu tại project-root CỦA NÓ (git-root của cwd nó đứng); worker không bao giờ thấy harness phát triển của xưởng — cách ly vị trí đến từ worktree-trong-tmp, đo định kỳ bằng canary item (worker tự khai môi trường, verify assert). Diễn tập/canary không bao giờ ghi vào nhật ký sự kiện thật.

Ba bất biến, tách bạch rõ để không ai đọc nhầm đây là sandbox:

- **Containment bằng chỉ dẫn + nhánh vứt-được, KHÔNG PHẢI sandbox.** Worker
  chạy full quyền của user hiện tại (per `worktree.mjs`'s "SAME-USER TRUST
  INVARIANT"); cô lập ở đây nghĩa là "nhánh/worktree riêng, sai thì vứt" (D4),
  không phải giới hạn hệ điều hành nào. Không tin containment này chặn được
  một worker cố ý phá hoại.
- **Work item phải do chính user tạo.** `dispatch.mjs`'s "TRUST INVARIANT":
  `verify` chạy như một shell command thật (goal-check, D3) — một item nạp từ
  nguồn không được rà soát là một injection vector trước khi tới dispatch.
  Không bao giờ nối một intake path bên ngoài/không tin cậy vào `work` mà
  thiếu một cửa review ở giữa.
- **Config `runner` section (`fgos config show`) là
  config THỰC THI ĐƯỢC, không phải dữ liệu thụ động.** Ai sửa được file này
  quyết định runner spawn tiến trình gì, với argument gì (per
  `dispatch.mjs`'s "TRUSTED-CONFIG NOTE"). File này committed (D2 — bền
  vĩnh viễn, review được như code) nhưng mang đúng mức tin cậy của code: chỉ
  áp dụng từ một checkout đã tin cậy sẵn.
- **Context ref tới kết quả vai/bước trước là đường dẫn tuyệt đối dưới
  `.fgos/assignments/` của main checkout.** Worker chỉ đọc, không ghi; runner
  kiểm sha256 lúc settle trước khi trao. Không mở rộng quyền đọc: worker vốn
  đọc được (`--ro-bind / /`, `hostRead: allow`). Câu trả lời của owner ở cổng
  người của một Workflow run cũng đi đường này (`gate-answer:` → file dưới
  `.fgos/workflow-runs/<id>/gate-answers/`): là input của owner, không phải
  output của agent khác, và brief nói rõ như vậy. Với `anonymizeInputs` các
  report được chép sang `<unitDir>/inputs/seat-*.md` để brief không lộ ai nói;
  đó chỉ là ẩn danh theo thứ được trao, không phải ranh giới đọc.
  Hợp đồng cấm worker *ghi* `.fgos`; Unit `blind: true` còn cấm nó *đọc* run state của
  peer (`.fgos/assignments`, `.fgos/workflow-runs`, `.fgos/dispatch-runs`, socket herdr,
  home và tiến trình của dispatch khác): vai blind chỉ đọc thư mục của chính nó (kết quả vai/bước trước tới nó dưới dạng bản chép nguyên byte
  trong `inputs/` của thư mục đó) và bị từ chối chạy nếu không thực thi được (`docs/platform/agent-confinement/spec.md#92-hostread-blind-worker-mù-trước-run-state-của-peer` §9.2).

Kênh agent-tới-agent thứ hai: **Agent Mailbox** (`docs/platform/agent-mailbox/spec.md`). Tin của một phiên agent gửi tới phiên khác là input lớp `peer` trong một khung (frame) (spec §5.5, §8): không bao giờ mang quyền của người dùng, không thay câu trả lời của người (câu trả lời của người chỉ đi đường decision-question), và `from` chỉ để ghi nguồn, không phải xác thực.

## Tham chiếu

`src/runner/work-compat.mjs` (deleted in c59e306753) (prompt) · `src/runner/dispatch/` (trust invariant) · `src/runner/worktree.mjs` (deleted after b9912669cd)
(same-user trust invariant) · `docs/platform/platform-foundations.md` L4 (`14ebeea9`)
· `docs/platform/runner/decisions/h-36d872fbb0e5.md#d-adr0005-runner-cô-lập-worker` (ADR-0005 Runner & cô lập worker, D3/D4).
