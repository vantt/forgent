---
id: ds-wa4uh5fx2k
title: "Revalidate the invocation and account config plan"
status: settled
source:
  - plan:261117-0833-standardize-invocation-and-account-config
  - p-w7ycay7zhm
created: 2026-11-29
---

# Revalidate the invocation and account config plan

```txt
discussion: settled
topic: draft plan plans/261117-0833-standardize-invocation-and-account-config (rank 2, supervisor-261129-0242-wake-drain)
shaper: head:shaper-invocation-account-config (fg-server2), 2026-11-29
domain: coding (domains/coding/AGENTS.md); owning component: config (fgos authority locate)
open owner questions: none; q-w6mxu4h26o answered A by the owner in this session 2026-11-29 (store record via the secretary)
```

## Hand-off cho planner

- **Outcome.** Kết thúc plan 261117-0833 bằng phần còn lại thật, không làm lại phần đã landed: trên mỗi máy fgOS chạy (fg-server, fg-server2, design-lap) config global và project không còn một hình dạng cũ nào cho invocation và account (không còn shell `runner.providers`, không còn trường launch ở `runner.executor`, không còn danh sách invocation global trùng standard, không còn description nói về hình dạng đã xoá); `runner.executor` mặc định thành một invocation để runner chỉ có một hình dạng executor trong bộ nhớ (p-w7ycay7zhm); hai bằng chứng sống còn treo (pool `gemini-lite` của mucdong ở tier thấp, quarantine mucdong) được chạy hoặc ghi thành nợ có tên.
- **Constraints.** Plan cũ giữ nguyên thư mục và `decisions.md` (lịch sử); planner viết lại `plan.md` thành phần còn lại, đánh dấu P0-P6 và P8 (phần config) là `done` kèm commit làm bằng chứng (§3 F1-F9), không mở lại chúng. Mọi ghi global qua `fgos config set|unset|patch --global --reason`, có backup trước, mỗi máy một lần, là host step có argv và executor tên rõ (ready-plan-runs-unattended). Mỗi lần probe tốn quota. Code mới (p-w7ycay7zhm) theo L10: chuyển mọi caller, xoá đường cũ cùng đợt; không thêm khoá config mới (RUL104). Không chạm `ak`/`ck`/`rtk`. Một proof sở hữu cho mỗi hành vi (design principle 8).
- **Non-goals.** Không đổi tên invocation nữa (D-ADR0077 đã chốt `<cli>-<transport>[-bwrap]`). Không đổi thuật toán lease, xếp hạng hay quarantine (RUL106). Không thêm `default: true` hay hàng lint đặt tên mới (mục Ideas của plan cũ; hàng guard id shape đã có ở `dadf298533`). Không xử lý p-v2x355vbgr (decide và seat binding lệch về gemini), p-l342hyqutt (pin tên invocation chưa khai) hay p-sozeraj6zq/p-wrmq4pnasu (ghế mặc định của head): đều là hàng riêng, xem §7. Không xoá twin Node `credentialStoreOf`/`providerAccountInventory` (authority ghi lý do giữ: mailbox lane và head start).
- **Acceptance criteria** (mark do owner chốt: q-w6mxu4h26o trả lời A, 2026-11-29):
  1. `[core]` Trên fg-server2: `fgos config check` không còn `config-redundant-value` cho `runner.executors.{claude,gemini}.invocations`, không còn khoá `runner.providers` (đã chạy repair `remove-empty-provider-accounts` của doctor), và `fgos dispatch explain --for review` / `--for code:implement` vẫn bind invocation `-bwrap` generic.
  2. `[core]` `runner.executor` mặc định được nạp thành một invocation; `runner.executor.command|args` không còn được đọc như trường launch, config global của fg-server2 không còn khai chúng; `npm test` và `cargo test --workspace` xanh (p-w7ycay7zhm).
  3. `[core]` `.fgos/config.yaml` của repo: description `xai` không còn nói profile `xai-vantt` hay `providers.xai`; không description executor nào nêu invocation hay hình dạng account đã xoá.
  4. `[debt-ok]` Cùng tiêu chí 1 trên fg-server và design-lap (máy khác, cần phiên ở máy đó; ghi nợ có tên nếu không tới được trong plan).
  5. `[debt-ok]` Một probe harness thành công cho `gemini-lite/mucdong` ở tier thấp; quarantine thủ công của mucdong (nếu còn) được gỡ qua cửa của nó sau probe direct `ok`, không sửa `state.json` tay.
  6. `[debt-ok]` `agy-cli-bwrap` (standard và global) có hay không `--new-project`: một lần chạy writer thật qua `agy-cli-bwrap` sửa được file trong worktree; nếu không, thêm cờ vào standard và một proof.
- **Open points that block only some parts.** Không còn. q-w6mxu4h26o = A: lead được ghi global trên fg-server2 (chỉ ba việc dọn của task-machine-cleanup, backup trước, `fgos config --global --reason`) và chạy tối đa 3 probe harness/direct trên account gemini. Câu trả lời này là câu hỏi "beyond the rule" của plan; planner ghi id này vào mục Unattended run, không hỏi lại.
- **Source ids.** plan 261117-0833 (P0-P8, `decisions.md` D1-D9); D-ADR0077 (tên invocation); RUL102, RUL105, RUL106 (`docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`); p-w7ycay7zhm; p-ag76llwilb (done).

## 1. Trạng thái hiện tại

Revalidate xong ngày 2026-11-29 trên fg-server2, đối chiếu main `7f280bbc08`. **Phần lớn plan đã landed trong hai ngày 2026-11-17/18**, qua plan này (P3, P5, P8 trên design-lap) và qua S5 `execution-read-door` (đã `done`): sửa brief agy (P1), luật tên `-bwrap` (P4, D-ADR0077), gemini qua agy, xoá suy luận `resourceBindings`, xoá trường launch ở executor và env `FGOS_HERDR_PROMPT_DELIVERY` (P6), đọc `llmAccounts` một mình và từ chối `runner.providers.<p>.accounts` theo tên (D3). Còn lại là dọn dẹp per-máy (P7, phần đuôi của P5), một mảnh code mà S5 để lại thành hàng p-w7ycay7zhm (đuôi của D5), và hai bằng chứng sống (P8, D7). P2 coi như đã trả lời (F6). Đã quyết hướng: planner viết lại `plan.md` cũ thành phần còn lại thay vì rút plan và mở plan mới (D-R2). Owner đã trả lời q-w6mxu4h26o = A (2026-11-29): mark core/debt-ok như hand-off, cho phép ghi global trên fg-server2 và tối đa 3 probe. Không còn điểm mở.

## 2. Mục tiêu & đề bài

Owner muốn chuẩn hoá và đơn giản hoá cách config invocation CLI và account provider mà vẫn giữ linh hoạt: mỗi CLI chỉ có dạng generic theo transport và confinement, account do lease chọn chứ không do tên invocation, một hình dạng kho account duy nhất (`runner.llmAccounts`), đường cũ bị xoá cùng đợt. Plan 261117-0833 được viết ngày 2026-11-17 cho mục tiêu đó nhưng còn ở `draft` vì planner chỉ bind với một discussion. Đề bài của discussion này: đối chiếu plan với main hôm nay, tách cái đã xong khỏi cái còn cần, và đưa phần còn cần thành một hand-off đủ outcome, constraint, non-goal, acceptance có mark để supervisor mở planner.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|------|-----------|-----------|
| F1 | P1 (brief agy trong pane herdr) đã landed: brief đi qua prompt door | rõ, xong | `dd26e81ddc` |
| F2 | P4 + D1 (luật tên): id là `<cli>-(cli\|herdr)[-bwrap]`, `-bwrap` đúng khi có `confinement.backend`; một test guard id shape trên standard và committed config | rõ, xong | `c563c2f5e7` (D-ADR0077), `dadf298533` |
| F3 | gemini chạy qua agy trong standard (`agy-cli-bwrap`, `agy-herdr-bwrap`), pin coding và committed config theo; flagship/frontier dùng `gemini-3.8-flash-high` vì agy từ chối gemini-4 | rõ, xong | `7d744361cd`, `2cd23c282e`, `2890999613` |
| F4 | P6 + D5 (phần lớn): executor không còn trường launch (bị từ chối theo tên), store chỉ là `credentialStore` khai báo, env `FGOS_HERDR_PROMPT_DELIVERY` đã xoá; `resourceBindings` trên invocation bị từ chối theo tên | rõ, xong | `b5d40d6ce2`, `9ebc239a9b`; `packages/execution/rust/src/runner_check.rs:793`; `rg FGOS_HERDR_PROMPT_DELIVERY src packages` rỗng |
| F5 | D3 code: `runner.providers.<p>.accounts` không rỗng bị từ chối theo tên; shell rỗng vẫn nạp được và repair `remove-empty-provider-accounts` của doctor xoá nó | rõ, xong | `9702daec00`; `src/runner/dispatch/llm-accounts.mjs:10`; `packages/config/contracts/doctor-rows.v1.json` |
| F6 | P2 (args agy headless): cả standard và global `agy-cli-bwrap` truyền `--settings` session-only với `toolPermission: always-proceed` + deny list, nên mối lo "writer `-p` dừng hỏi quyền" đã được giải bằng cơ chế khác `--mode accept-edits`. Chỉ còn `--new-project` chưa chứng minh cần hay không | rõ (quyền), **chưa rõ** (`--new-project`) | `d98436dd77`; `core/config-standard/runner.yaml` agy-cli-bwrap args; `~/.fgos/config.yaml` fg-server2; P5 ghi `fgos run` gemini thật ok (không nói writer) |
| F7 | P3 trên fg-server2: mọi invocation global đã generic (`claude-cli`, `claude-cli-bwrap`, `claude-herdr-bwrap`, `claude-herdr-bypass-bwrap`, `pi-*-bwrap`, `codex-*-bwrap`, `agy-*-bwrap`). `claude-herdr-bypass-bwrap` là biến thể cấu trúc, đúng luật "biến thể là invocation riêng" | rõ, xong | `grep id: ~/.fgos/config.yaml` |
| F8 | P5 đã áp trên design-lap (2026-11-17) và fg-server2 (p-ag76llwilb done). Còn shell rỗng `runner.providers.{openai,gemini,z-ai,deepseek,xai}: {}` trong config global fg-server2 | rõ, còn dọn | `~/.fgos/config.yaml:344-358`; phase-05 "Door finding" |
| F9 | P8 đã áp: cell gemini thấp liệt kê `gemini` rồi `@gemini-lite` (mucdong), flagship/frontier chỉ pool `gemini`; bằng chứng sống probe mucdong tier thấp còn treo | rõ, còn probe | phase-08 "Applied"; `~/.fgos/config.yaml` modelPolicies.gemini |
| F10 | D4/P7 bước 4: `fgos config check` báo `config-redundant-value` cho `runner.executors.claude.invocations` và `gemini.invocations` global trên fg-server2; trên máy này chỉ có workspace `forgent` và `doors-audit-fixture` được activate, nên điều kiện "mọi workspace chạy release có standard mới" đã thoả | rõ | `fgos config check --json` (2026-11-29); `ls ~/projects/*/.fgos/installation/activation.json` |
| F11 | D5 phần còn lại: `runner.executor` mặc định vẫn là `command` + `args` (global fg-server2 dòng 7-21) chứ không phải invocation; S5 để lại thành hàng p-w7ycay7zhm | rõ, còn code | `~/.fgos/config.yaml:7-21`; `plans/backlog/p-w7ycay7zhm-*.md` |
| F12 | P7 bước 2-3 (description cũ): global fg-server2 không còn description executor agent; project `.fgos/config.yaml:135` description `xai` vẫn nói profile `xai-vantt` và `providers.xai` trong `config.json` | rõ, còn dọn | `git show main:.fgos/config.yaml` |
| F13 | P7 bước 1 (quarantine mucdong 2026-10-09): phase-08 ghi "earlier quarantine is already cleared" khi tách pool; chưa kiểm lại trạng thái hôm nay vì sandbox shaper không đọc được `~/.fgos/private` và state | **chưa rõ** | phase-08 Risks; sandbox: `~/.fgos/private` rỗng từ phiên này |
| F14 | fg-server và design-lap: không quan sát được từ fg-server2; trạng thái global ở đó chưa kiểm | **chưa rõ** | ngoài máy |
| F15 | Twin Node `credentialStoreOf`, `deriveLegacyInventory` còn tồn tại có chủ ý (mailbox lane, head start), không còn suy luận từ `resourceBindings` | rõ, giữ | `packages/component-authority/model/doors/derive-executor-facts.yaml:27` |
| F16 | Plan cũ ghi "Files this plan must not edit" (packages/seat-binding, bind.mjs, standard) vì chia việc với S5; S5 đã `done`, ràng buộc đó hết hiệu lực | rõ | `plans/261115-2328-execution-read-door/plan.md` status done |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Nguồn |
|------|-----------|-------|
| D-R1 | Giữ nguyên các quyết định owner đã trả lời của plan cũ (D1 A, D2 A, D3 A, D4 A, D5 A, D8, Q-A, Q-B); không hỏi lại | `decisions.md` của plan 261117-0833 (owner 2026-11-17); D1 đã thành D-ADR0077 |
| D-R2 | Planner viết lại `plan.md` của 261117-0833 thành phần còn lại (P0-P6, P8-config đánh `done` kèm commit), không rút plan và mở plan mới: giữ lịch sử và `decisions.md` ở một chỗ, ít file hơn | phân tích §3; RUL11 (gom trong phạm vi) |
| D-R3 | Đuôi D5 (p-w7ycay7zhm, `runner.executor` thành invocation) vào phạm vi plan này: owner đã chọn D5 A ngày 2026-11-17, S5 chỉ hoãn nó thành hàng | `decisions.md` D5; F11 |
| D-R5 | Mark tiêu chí: 1-3 core, 4-6 debt-ok; lead được ghi global trên fg-server2 (ba việc dọn, có backup) và tối đa 3 probe gemini; không khoá mới, không đổi tên, không ghi máy khác, không sửa state.json tay | owner trả lời A cho q-w6mxu4h26o, 2026-11-29 |
| D-R4 | P2 đóng như đã trả lời bằng `--settings` (F6); chỉ giữ lại câu hỏi `--new-project` dưới dạng tiêu chí debt-ok có bằng chứng sống | F6 |

D-R1 đến D-R4 là quyết định nguồn đã có sẵn (distill) hoặc suy thẳng từ nó, không phải quyết định mới từ một câu trả lời.

## 5. Q&A log

- **2026-11-29 (distill/revalidate).** Nguồn: `plans/261117-0833-standardize-invocation-and-account-config/{plan,decisions,phase-0*}.md`, đối chiếu `git log --since=2026-11-17` trên `src/runner/dispatch/*`, `core/config-standard/runner.yaml`, `packages/agent-protocol/rust/src/terminal/agy.rs`, `src/runner/dispatch/assignment-runner.mjs`; config global fg-server2; `fgos config check`; `fgos dispatch explain --for review`; backlog. Rút ra: F1-F16, D-R1-D-R4, hand-off. Gửi q-w6mxu4h26o (mark + ghi global + probe).
- **2026-11-29.** Owner trả lời q-w6mxu4h26o trực tiếp trong phiên shaper: "A". Ghi vào §4 (D-R5) và hand-off; nhờ secretary ghi câu trả lời vào question store (shaper không có quyền answer).

## 6. Thiết kế đã chốt {#design}

Không có thiết kế mới: hình dạng đích của plan cũ đã đứng trong code. Mỗi executor agent khai invocation generic tên `<cli>-<transport>[-bwrap]`; mỗi invocation confined đọc login qua `credentialStore`, account do lease chọn từ `runner.llmAccounts`; biến thể cấu trúc (như bypass) là invocation riêng chỉ tới được qua pin. Phần còn lại là đưa dữ liệu trên từng máy về đúng hình dạng đó và xoá hình dạng cuối cùng còn sống song song (`runner.executor` với `command`/`args`).

```mermaid
flowchart LR
  subgraph done["Đã landed (2026-11-17/18)"]
    P1[P1 brief agy] --- P4[P4 tên -bwrap D-ADR0077] --- P6[P6 xoá đường cũ, S5] --- D3[llmAccounts đọc một mình]
  end
  subgraph left["Còn lại (plan viết lại)"]
    T1[task-executor-default: runner.executor thành invocation, code] 
    T2[task-repo-config: description xai]
    T3[task-machine-cleanup: mỗi máy unset list trùng, xoá shell providers, bỏ runner.executor launch]
    T4[task-live-proofs: mucdong tier thấp, quarantine, agy --new-project]
  end
  T1 --> T3
```

`task-machine-cleanup` bỏ `runner.executor.command|args` global chỉ sau khi `task-executor-default` landed và release mới được activate trên máy đó; các bước unset list trùng và xoá shell providers không chờ.

## 7. Danh mục hạng mục / task {#tasks}

### task-executor-default {#task-executor-default}
- Goal: `runner.executor` mặc định được nạp thành một invocation; một hình dạng executor trong bộ nhớ (p-w7ycay7zhm).
- D-IDs: D-R3. Sibling: trước task-machine-cleanup (bước runner.executor).
- Verify nháp: `npm test`, `cargo test --workspace`; `fgos dispatch explain --for execute` với config chỉ có `runner.executor`.

### task-repo-config {#task-repo-config}
- Goal: description executor trong `.fgos/config.yaml` không nhắc hình dạng đã xoá (F12), qua `fgos config set`.
- Verify nháp: `rg -n "xai-vantt|providers\.xai|omp-gemini" .fgos/config.yaml` rỗng; `fgos config check` không tăng finding.

### task-machine-cleanup {#task-machine-cleanup}
- Goal: trên mỗi máy, backup rồi `fgos config unset --global runner.executors.{claude,gemini}.invocations --acknowledge-comment-loss --reason "equals the standard"`; `fgos doctor --fix` cho `remove-empty-provider-accounts`; sau task-executor-default, bỏ `runner.executor` launch fields global.
- D-IDs: D-R1 (D4). Được phép theo D-R5 (q-w6mxu4h26o = A). fg-server, design-lap: debt-ok.
- Verify nháp: `fgos config check --json` không còn `config-redundant-value` cho invocations, không còn `runner.providers`; `fgos dispatch explain --for review` vẫn `agy-*-bwrap` hoặc claude generic.

### task-live-proofs {#task-live-proofs}
- Goal: `fgos dispatch probe-account --provider gemini --account mucdong --leg harness` ở tier thấp; quarantine mucdong gỡ qua cửa nếu còn; một writer thật qua `agy-cli-bwrap` (F6).
- D-IDs: D-R4. Tốn quota, được phép tối đa 3 probe theo D-R5. Mọi tiêu chí debt-ok.

Hàng liên quan nhưng ngoài phạm vi (không gom): p-v2x355vbgr (decide và seat binding lệch về gemini), p-l342hyqutt (pin tên invocation chưa khai không bị từ chối lúc nạp), p-sozeraj6zq và p-wrmq4pnasu (ghế mặc định của head), p-n7k252st2o (fallback code:implement sang deepseek lỗi refresh).
