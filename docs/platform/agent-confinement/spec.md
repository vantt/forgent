---
area: agent-confinement-authority
updated: 2026-10-23
coverage: implemented
---

# Spec: Agent Confinement Authority

```txt
Document type: Specification
Audience: Maintainer, implementer, agent
Purpose: Define the stated scope and preserve its source provenance and limits
Design status: Accepted at atomic cutover
Implementation: Carriage only; current implementation truth is not certified
Provenance: docs/specs/confinement-authority.md at 947dc310396071a4d530216d5c06d05993d63bf5
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The document scope stated above; source implementation limits remain explicit
Use this when: Reading or changing the stated scope and its contracts
Do not use this for: Standalone implemented-behavior proof or claims outside the stated scope
Last reviewed: No current review date recorded; retained source dates are historical
Related:
- Source coordinate (provenance only; not a reader destination): `docs/specs/confinement-authority.md` at `947dc310396071a4d530216d5c06d05993d63bf5`
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

> Source carriage: Split companions are listed in the area portal; original section numbers are retained. Implementation corrections: only identified false current sentences corrected; evidence: src/runner/dispatch/adapters.mjs (retired; last at `85760c6f2`):20-33; src/runner/dispatch/confinement/backend-registry.mjs (retired; last at `85760c6f2`):52-58; packages/execution/engine/tests/transport_round.rs (`declared_confinement_is_refused_or_reported_as_the_node_round_did`); migration commit 5a42bc376; review-8-specs-ui-truth.md U24 (committed live-config evidence, no configuration read this turn).


> **Trạng thái:** IMPLEMENTED. Đã được hiện thực hoá hoàn chỉnh qua track `confinement-authority-implementation` (P00-P07).
> Một cửa runtime duy nhất `prepareConfinementForLaunch` (chạy `assessAndPrepare`, `confinement/authority.mjs`) bảo vệ mọi attempt ngoại trình (`cli-spawn`, `herdr-spawn`)
> trước khi run supervisor chạy agent; không còn cửa "vừa chuẩn bị vừa chạy adapter" (`executeThroughConfinement`) nào. Backend registry `~/.fgos/confinement-backends.json` quản lý backend instances máy chủ,
> driver `bwrap` v1 bảo đảm fail-closed cho `required` với 9 falsification probes (8 probe gốc cộng `machine-private-hidden`, §9.3; probe thứ mười `peer-run-hidden` chỉ cho blind). Các invocation bwrap hiện dùng backend reference `confinement.backend: bwrap`;
> các executor id cũ `claude-bwrap`, `agy-bwrap`, `codex-bwrap` đã được hợp nhất thành các invocation cli/cli-bwrap.
> Live migration đã được thực hiện, không còn chỉ ở fixture hay deferred. Live dogfood
> coordination đã chứng minh multi-agent cross-provider enforcement trên đường observe/legacy hiện có, không phụ thuộc migration nói trên.
> Chế độ strict mode (`runner.confinement.strict`) mặc định giữ `false` với chẩn đoán sẵn sàng từ `fgos doctor` (xem R1 decision).
>
> **Nguồn:** RUN1
> `plans/reports/architecture-advisory-panel-260909-2107-confinement-authority-fgos-dispatch-report.md`,
> RUN2
> `plans/reports/architecture-advisory-panel-260910-0216-confinement-authority-run2-decision-and-run1-comparison-report.md`,
> và source được đối chiếu ngày 2026-09-11.

## 1. Quyết định kiến trúc

fgOS sẽ có **một cửa runtime duy nhất** cho mỗi lần đưa agent ra ngoài process:

```text
prepareConfinementForLaunch(request, opts) -> attempt đã prepare (invocation, descriptor finalization, launch envelope) + attestation `prepared`
```

Mọi đường dispatch phải đi qua cửa này sau khi đã có đầy đủ `cwd`,
`repoRoot`, `runDir`, executor, invocation và adapter, nhưng trước khi agent
được chạy. Agent chạy như một attempt dưới run supervisor
(`docs/platform/run-supervisor/spec.md`), nên Authority chỉ chuẩn bị và attest; không
production call site nào tra hay gọi execute function của adapter, và adapter
`cli-spawn`/`herdr-spawn` từ chối bằng tên khi bị gọi trực tiếp (`transport.mjs`).
Guard R8 trong `test/architecture.test.mjs` giữ bất biến này.

Bên trong cửa có nhiều bước: resolve policy, compile plan, prepare backend và
attest; execute và dọn home thuộc attempt (run supervisor, finalize-home của adopt). Đó là **nhiều phase trong một authority**, không
phải hai cửa. Config validation cũng không phải cửa runtime; nó chỉ từ chối
cấu hình sai trước khi có dispatch.

Kết luận “không thể một cửa vì `runDir` sinh muộn” của RUN2 chỉ đúng nếu vẫn
đặt cửa ở `resolveExecutorConfig`. Nó không phải ràng buộc kiến trúc. Điểm kích
hoạt đúng là seam chung ngay trước khi attempt được giao cho supervisor
(`executeAssignment`, `assignment-runner.mjs`). Ở seam này đã có invocation đã
resolve và `runDir` cụ thể.

### 1.1 Vì sao một cửa quan trọng

- Không adapter nào có thể quên đọc `confinement`, như adapter `cli-spawn` từng quên.
- Attestation và hành vi được sinh bởi cùng một authority; không còn đường
  “khai một nơi, spawn một nơi khác”.
- Thêm adapter hoặc backend mới không tạo thêm enforcement point.
- Policy dùng được dữ kiện runtime mà không đẩy logic confinement ngược vào resolver.
- Audit call graph chỉ cần chứng minh không có production call site nào gọi
  executor adapter ngoài Agent Confinement Authority.

## 2. Vấn đề lịch sử và giải pháp đã chốt

Trước track `confinement-authority-implementation`, hệ thống có hai cơ chế phân mảnh:
1. **Session hygiene:** `confinement: {privateHome, isolatedSession, ownWorktree}` chỉ áp dụng trong `herdr-round.mjs`.
2. **OS filesystem:** argv `bwrap` viết tay rải rác trong cấu hình executor (`claude-bwrap`, `agy-bwrap`, `codex-bwrap`).

Bốn đường fail-open đã được xác nhận và đóng triệt để:

| ID | Đường hở lịch sử | Giải pháp đã đóng (Settled) |
|---|---|---|
| F-a | Adapter `cli-spawn` bỏ qua field `confinement` | Hoàn thành ở P04: adapter bắt buộc tiêu thụ invocation đã prepare bởi Authority. Nay thân adapter đã bị xoá: attempt chạy dưới run supervisor với invocation đã prepare, và gọi adapter trực tiếp bị từ chối bằng tên; không còn đường unconfined ngầm. |
| F-b | `invocations[].confinement` không validate nhưng lại ưu tiên hơn | Hoàn thành ở P02/P04: validate nghiêm ngặt invocation override; cấm hạ cấp control, cấm thêm grant, cấm đổi policy id hay flip unconfined. |
| F-c | capability không có `prefer` rơi về executor không confinement | Hoàn thành ở P04: fallback preserve anchor gốc và mang theo policy của anchor đó. |
| F-d | `establishConfinement` không có khai báo vẫn trả kết quả thành công | Hoàn thành ở P04/P05: `ownWorktree` đơn lẻ không còn được coi là `confined: true`; hàm dùng chung `evaluateBypassPairing` ép buộc bypass phải có đủ privateHome, isolatedSession và ownWorktree. |

Cả hai cơ chế đã được hợp nhất dưới một cửa Confinement Authority runtime.

## 3. Mục tiêu và phi mục tiêu

### 3.1 Mục tiêu

1. Mỗi dispatch có một kết quả rõ ràng: `enforced`, `unconfined`,
   `degraded`, `refused` hoặc `unknown`.
2. Policy được so với năng lực backend và hành vi thực tế; mismatch không bao
   giờ bị nuốt im.
3. Dispatch `required` phải fail closed trước khi agent chạy.
4. Vùng ghi được cấp theo tài nguyên runtime của chính dispatch, đặc biệt
   `runDir`, không bằng absolute path machine-specific trong config.
5. Contract diễn tả đúng từng trục bảo vệ, không dùng nhãn mơ hồ như
   `read-only` để overclaim.
6. Hỗ trợ nhiều loại backend và nhiều backend instance mà không đổi contract
   của caller; mỗi dispatch vẫn chỉ dùng đúng một backend instance.
7. Một implementation đầu tiên nhỏ vẫn là tập con hợp lệ của contract đích.

### 3.2 Phi mục tiêu

- Không chọn executor thay `resolve.mjs`.
- Không biến worktree hay main-checkout lock thành security boundary.
- Không đưa policy theo role/tier vào `assignment-policy.mjs`.
- Không thay contract CLI `decide`/`execute`.
- Không tuyên bố bwrap hiện tại ngăn mọi secret hay network egress. Điều nó tuyên bố: **attempt chỉ thấy login của chính nó** (từ 2026-11-06, quyết định HARDEN 61 3b): mọi kho login khác của máy và mọi root chứa private home bị che (§9.3); `~/.config/gh` và `~/.ssh` (vì text nạp cho seat bị confine bảo dùng, chưa đo lần chạy thật, §9.3), socket abstract namespace và dịch vụ localhost vẫn tới được (giới hạn cuối §9.3, backlog `p-x4qeqdvfl5`).
- Không buộc mọi backend driver phải có cùng một schema cấu hình hay cách
  prepare invocation.

### 3.3 Use case đích và cách dùng mặc định

Contract này cần bao phủ ba nhóm use case: agent phân tích/review chỉ được ghi
artifact của dispatch; agent thực hiện thay đổi trong workspace được cấp quyền;
và các executor chạy trên container, máy khác hoặc policy network/secret chặt
hơn. Các use case sau dùng cùng policy, grant và attestation contract; backend
và support matrix quyết định phần nào đã chạy được.

Default implementation phục vụ hai nhóm đầu qua hai policy: workspace read-only
với `host-write-denied`, writable với `workspace-write` theo grant cụ thể;
`run-output` là vùng ghi riêng của dispatch, và private home là vùng tạm do
backend quản lý. Người dùng không cần biết argv hay backend primitive để dùng
default. Setup/doctor phải làm lộ trạng thái registry, prerequisite và probe
freshness theo các registry hiện có; tài liệu này không tự tạo thêm command hay
quy tắc precedence ngoài distribution spec.

## 4. Threat model

Contract diễn tả riêng từng trục. Không có một boolean `confined` chung cho mọi
ý nghĩa.

| Trục | Giá trị chuẩn | Default đầu tiên |
|---|---|---|
| `hostWrite` | `deny` / `allow` | `deny`, trừ các grant được cấp |
| `hostRead` | `deny` / `blind` / `allow` | `allow` |
| `networkEgress` | `deny` / `allow` / `filtered` | `allow` |
| `process` | `isolated` / `host` | `host` |
| `home` | `private` / `host` | `host`; `private` khi policy yêu cầu |
| `session` | `isolated` / `shared` | `shared`; `isolated` khi policy yêu cầu |
| `workspace` | `own` / `shared` | derive từ dispatch context |

session/workspace là context requirement trong policy chung, không phải OS
protection. Authority assess từ trusted dispatch/provisioning evidence rồi hợp
coverage driver. workspace own không tự cấp write grant hay thành sandbox.

Default bwrap đầu tiên chỉ đảm bảo trong cây process được Authority khởi chạy:
**agent không ghi filesystem trực tiếp lên host ngoài các write grant được liệt
kê**, bao gồm ghi qua file descriptor kế thừa. Backend phải đóng hoặc giới hạn
descriptor có thể ghi ngoài grant; không chứng minh được thì coverage hostWrite
là unknown và required refuse. Stdio chỉ được nối tới kênh output do Authority
quản lý, không truyền descriptor ghi file host tùy ý. Tác động gián tiếp qua daemon/service host,
socket của host, credential broker, network peer, hoặc một process được spawn
ngoài sandbox nằm ngoài cam kết `hostWrite` cho đến khi có control riêng và
probe chứng minh. Attestation phải nói rõ các kênh đã được cover và các kênh
ngoài phạm vi. Nó không đảm bảo bí mật không bị đọc, network bị chặn, hay
process namespace được cô lập.

Backend-private scratch (ví dụ `/tmp` riêng của launch, §9.1) không cần host resource grant.
Driver phải công bố scratch trong proof profile;
probe được phép ghi ở đó, nhưng phải chứng minh không alias sang host path của ai khác.
Private home trên host disk vẫn cần grant, khác với scratch.

Contract có thể thêm control về secret, network, syscall, CPU/memory và remote
execution sau này mà không đổi nghĩa các control đã có.

## 5. Component boundary

### 5.1 Vị trí và parent

Component dự kiến sống tại `src/runner/dispatch/confinement/` (Node files retired; last at `b7c0fa4f77`), là component con
của dispatch Infra. Host `fgos dispatch` (`apps/fgos/src/wiring/dispatch_subs.rs`) công bố cửa runtime; caller
không import backend hay adapter execute function trực tiếp.

Agent Confinement Authority sở hữu:

- normalize và validate confinement policy;
- so minimum requirement với năng lực backend, không cho phép hạ policy;
- resolve resource grant thành path/runtime handle cụ thể;
- resolve backend instance mà executor đã chọn qua registry cấu hình;
- compile một `ConfinementPlan` bất biến;
- prepare invocation/context cho adapter;
- validate resource binding rồi giao resolved binding cho backend driver; driver
  materialize sandbox invocation từ binding đã được duyệt;
- chuẩn bị launch (invocation đã duyệt, descriptor finalization, launch envelope) cho đúng một adapter; việc chạy agent thuộc run supervisor;
- phát attestation `prepared` hoặc `refused` trước khi agent chạy;
- từ chối trước spawn khi requirement không thể đáp ứng.

Agent Confinement Authority không sở hữu:

- chọn capability, executor hoặc model;
- tạo worktree hay quyết định assignment;
- nội dung prompt;
- lifecycle state của work item;
- implementation của từng executor adapter;
- probe độc lập dùng để falsify backend.

### 5.2 Quy tắc dependency

1. Hai đường trong `dispatch/cli.mjs` resolve executor như hiện tại.
2. Mỗi đường tạo hoặc nhận `runDir` trước.
3. Mỗi đường gọi cùng `prepareConfinementForLaunch`.
4. Không production code nào tra adapter execute function từ registry (`EXECUTOR_ADAPTERS[...]`); guard R8 kiểm.
5. Config validator chỉ đọc metadata registry, không nắm execute handle.
6. Backend không được tự spawn agent. Backend chỉ prepare guarded invocation và
   lifecycle cleanup; Authority vẫn giữ quyền execute.

Quy tắc 4 và 6 làm cho “một cửa” kiểm được bằng code, không chỉ là cách gọi tên.
Registry adapter chỉ còn metadata (`locus`, contract invocation và receipt đã
prepare); execute handle của nó từ chối bằng tên vì agent chạy dưới supervisor.

Adapter metadata có `locus: local-process | remote-http | herdr-pane`. cli-spawn là
local-process; http là remote-http; herdr-spawn là herdr-pane dù request được gửi từ host. Bwrap chỉ nhận
local-process, không coi việc bọc HTTP client là confine remote agent.
In-process Agent/Task tool nằm ngoài execution authority này: dispatch ghi
`authorityScope: external-harness`, attestation null, không gọi đó là unconfined.
Capability required không được dispatch in-process khi chưa có trusted harness
attestation contract đáp ứng policy; phải refuse thay vì bỏ requirement.

## 7. Luồng runtime một cửa

```mermaid
sequenceDiagram
    participant C as Dispatch caller
    participant R as Executor resolver
    participant D as Run allocator
    participant A as Agent Confinement Authority
    participant B as Backend registry
    participant S as Run supervisor
    participant G as Agent

    C->>R: resolve capability/executor/invocation
    R-->>C: resolved invocation + policy source
    C->>D: open or accept runDir
    D-->>C: concrete runDir
    C->>A: prepareConfinementForLaunch(request)
    A->>A: normalize requirement + resolve grants
    alt explicit unconfined
        A->>A: record opt-out plan
        A-->>C: original invocation + unconfined attestation
    else required or preferred
        A->>B: resolve instance + assess coverage
        B-->>A: coverage + mismatches
        A->>A: decide + compile immutable plan
        alt required control unavailable or mismatch
            A-->>C: refused attestation (no launch)
        else allowed
            A->>B: prepare approved plan
            B-->>A: prepared invocation + exact claims + cleanup
            A->>A: attest prepared + publish finalization descriptor and launch envelope
            A-->>C: prepared attempt
        end
    end
    C->>S: hand over the prepared attempt
    S->>G: launch gate starts the agent under the prepared invocation
    G-->>S: result
    S-->>C: receipt (home removed later by finalize-home)
```

Không có mũi tên từ caller tới adapter hay tới agent mà không qua Authority. Đây là bất biến kiến trúc cốt lõi.

## 8. Policy resolution và edge cases

### 8.1 Quy tắc hợp nhất

1. Capability policy là minimum.
2. Invocation override chỉ được tăng bảo vệ hoặc thu hẹp grant.
3. Executor phải tham chiếu tối đa một backend instance. Backend đó phải cover
   minimum policy; không thành phần nào được tự hạ policy.
4. Project config ghi đè global theo contract distribution, sau đó toàn bộ kết
   quả được validate lại như một config duy nhất.
5. Backend instance không tồn tại, bị disable, có config sai hoặc dùng driver
   type không đăng ký là config error trước dispatch.
6. Không có strategy, priority list hay automatic backend fallback.
7. Project-over-global merge không nhận định nghĩa `confinementBackends`; backend
   ID chỉ được resolve từ machine registry.

### 8.2 `required`, `preferred`, `unconfined`

- `required`: backend/host không đủ thì refuse, không fallback spawn trần.
- `preferred`: chỉ được chạy degraded khi caller đã chọn mode này; outcome phải
  là `degraded`, có lý do và exact coverage.
- `unconfined`: opt-out tường minh, có audit record. Omission không đồng nghĩa
  `unconfined`.

Preferred đạt đầy đủ yêu cầu vẫn ghi enforced. Khi thiếu protection coverage
hoặc proof freshness, Authority có thể compile degrade với exact effective
controls, nhưng readiness, path validation, trusted registry, prepared-plan
consistency và durable record vẫn bắt buộc. Backend đã chọn phải prepare đúng
phần protection đã assess; không được chạy invocation gốc khi prepare throw.
Không có backend thì Authority dùng đường direct không sandbox, backend null,
coverage ghi protection thiếu, chỉ resolve được host resources sẵn có; không
tạo private home hay giả lập remote delivery. Need/binding không thể đáp ứng
dẫn tới refuse. Sau spawn có mismatch ngoài kế hoạch degrade thì failed;
preferred không cho phép nuốt vi phạm ngoài mức giảm đã ghi trước spawn.

Vì vậy “host không hỗ trợ thì sao” không cần một global answer gây cứng. Nghĩa
nằm trong mode của requirement và giữ ổn định qua Linux, macOS, container,
remote.

### 8.3 Resource grant

- `run-output` luôn resolve thành run directory của chính dispatch.
- Path được canonicalize; symlink escape hoặc prefix-string match không hợp lệ.
- Grant write vào assignment store rộng hơn `run-output` không nằm trong default.
- Credential grant mặc định read-only và không lộ secret value vào plan/event.
- Backend không biểu diễn được grant phải trả `unsupported`, không bỏ qua grant.
- Hai dispatch không được có cùng writable `run-output` identity.

### 8.4 Fallback executor

Policy gắn với capability, không gắn với tên command. Nếu resolver chọn global
executor hoặc executor khác, Authority vẫn nhận cùng minimum policy và từ chối
nếu backend của executor mới không cover. F-c vì thế bị đóng mà không cần đoán
`command === 'bwrap'`.

Authority không đổi backend để cứu một executor không tương thích. Nếu cùng một
agent cần chạy được trên hai hạ tầng, config khai hai execution profile rõ ràng,
ví dụ `codex-bwrap` và `codex-container`; mỗi profile tham chiếu một backend
instance và capability chọn executor phù hợp. Đây vẫn là lựa chọn executor bình
thường, không phải backend fallback ẩn.

### 8.5 Adapter mới

Adapter mới chỉ chạy khi đã đăng ký metadata và là một attempt dưới run supervisor
(execute handle của nó không được gọi trực tiếp). Adapter không hiểu confinement policy; nó chỉ nhận prepared
invocation/context. Invocation khai `credentialStore` (store nó đọc, biến env trỏ
tới home, file cần chép) chuẩn trước cửa; Authority resolve và validate, còn
backend driver chỉ trỏ biến đó vào private home và chép đúng file đã khai.

### 8.6 Crash và cleanup

Nghĩa vụ chung của Authority là giữ evidence/ownership identity và chỉ cho phép
dọn sau khi execution đã dừng; recovery mechanics được chọn theo driver profile.
Local-bwrap-v1 dùng thư mục tạm theo dispatchId tạo dưới trusted root, ownership
marker trước allocation và finally idempotent. Home của một attempt (marker bản 2,
`attemptId`) chỉ do bước finalize-home của adopt dọn, khi khoá attempt trống và
miền tiến trình rỗng; không còn reaper phán home theo pid, pane hay tuổi.
Host-disk private home không tự biến mất khi process exit. Không cần remote lease/journal engine
cho default local. Phần journal/lease dưới đây áp dụng profile có resource sống
ngoài process local (remote/container detached), không phải gate chung của S4.

Attestation `prepared` được ghi trước adapter call. Cleanup chạy trong
`finally`; partial prepare cũng phải cung cấp cleanup handle như quy định ở
§6.5. Cleanup failure không được biến execution chưa rõ thành thành công, và
không được che mất execution result đã có. Nếu Authority crash sau khi prepare,
run record giữ phase cuối cùng và adopt kết thúc attempt còn dở (`sweepAttempts` là cửa duy nhất, nay nằm ở `packages/run-supervisor/rust/src/controller/`: đầu mỗi `fgos run`, đầu vòng runner, `fgos doctor --fix`). (retired; last at `85760c6f2`)

**Home thuộc về attempt, không thuộc về tiến trình (2026-10-18, thay luật binding 2026-10-15).** Authority không còn `bind`/`markLaunched`/`retain` và marker không còn trường `paneId`, `terminalKey`, `herdrEndpoint`, `herdrSession`, `binderPid`, `binderStartTime`, `boundAt`, `launchedAt`, `retainedAt`; finalizer chỉ chấp nhận `credentialKept` là thay đổi sau prepare, mọi thay đổi khác là `ownership-marker-mismatch`. Pane do terminal-control giữ theo khoá, không liên quan tới việc home còn hay mất. Một lượt chạy herdr-spawn luôn là attempt của run supervisor: yêu cầu không mang `attemptId` bị từ chối với `attempt-required` và file herdr-launch-command không còn nơi ghi. Dispatch ngoài cửa assignment (không có attempt) vẫn ghi marker bản 1 (`pid`) và tự dọn home khi settle; nếu process của nó chết thì không sweep nào phán home đó: `fgos doctor` (`confinement-orphaned-resources-reaped`) nêu tên và chỉ `--fix` tường minh của chủ máy mới dọn (theo pid).

Với profile remote/container detached, Authority cấp resource identity và ghi allocation intent bền vững trước mỗi
side effect prepare; driver tạo theo identity đó một cách idempotent. Journal
ghi dispatch id, backend snapshot reference, resource locator, lease/execution
identity và trạng thái allocation/collection/cleanup, không chứa credential.
Callback cleanup chỉ là tối ưu trong process; recovery không phụ thuộc callback.
Recovery phải lấy lease độc quyền, kiểm tra liveness bằng execution
identity chống PID reuse, dừng và xác nhận cả execution tree trước khi collect
và cleanup idempotent. Timeout/cancel cũng tuân cùng thứ tự. Không liên lạc được
remote thì giữ unknown và cleanup pending, không suy agent đã dừng; reconnect
hoặc backend lease-expiry có proof mới cho phép dọn. Resource chưa collect được
giữ cho recovery, không xóa vì agent đã exit. Doctor dùng cùng registry
setup/doctor; backend không có recovery contract này chưa được nhận required.

Local profile chỉ phải đáp ứng invariants ownership/liveness/idempotence nêu
trên, không phải triển khai journal/lease schema của remote.

### 8.7 Bảng tình huống chuẩn

| Tình huống | Trước spawn | Kết quả cuối |
|---|---|---|
| Required, đủ coverage/readiness/proof | prepare rồi execute | enforced khi receipt/evidence khớp |
| Required, proof stale | tự refresh probe trước spawn | pass thì execute; fail/timeout thì refused |
| Preferred, thiếu network protection nhưng đủ needs | ghi degrade rồi execute phần đã assess | degraded |
| Preferred không backend, need private home chưa có | refuse, zero spawn | refused |
| Grant read-write, backend chỉ read, need read | coverage/readiness satisfied | có thể enforced |
| Grant read-write, backend chỉ read, need write | readiness unsatisfied, zero spawn | refused ở mọi mode |
| Prepare tạo resource rồi Authority crash | phục hồi theo profile (local marker hoặc journal) | unknown tới khi recovery có bằng chứng |
| Remote mất kết nối sau started | không suy đã dừng | failed/unknown, cleanup pending |
| Collect artifact thất bại | agent đã chạy, không refusal hồi tố | failed, giữ resource để thu lại |

## 9. Default implementation đầu tiên

Default nhỏ nhất có ích:

1. Một backend driver `bwrap` và một backend instance `bwrap` trong machine
   registry.
2. Hai built-in policy `host-write-denied` và `workspace-write` (§6.2):
   `hostWrite: deny`; host-write-denied cấp `run-output` và backend-managed
   `private-home`; read grant `executor-credentials`;
   `hostRead/networkEgress/process` lần lượt cho phép `allow/allow/host` và
   không được trình bày như restriction;
   workspace-write thêm workspace/git-metadata grant theo ownership/readiness;
   private home tùy nhu cầu provider, không là control bắt buộc của built-in;
   private home cho Codex được provider normalizer diễn tả bằng resource binding
   chuẩn, backend không biết đó là Codex.
3. Migration ba executor bwrap khỏi argv hardcode; mỗi executor tham chiếu
   singular backend instance `bwrap`.
4. Giữ tên `claude-bwrap`, `agy-bwrap`, `codex-bwrap` để không phá evidence
   trail và capability binding.
5. Shape cũ của herdr được normalize và đi qua cùng Authority. Việc di dời
   provisioning khỏi `herdr-round.mjs` có thể ship sau, nhưng chưa di dời xong
   thì maturity một cửa chỉ được ghi là `partial`.
6. Mọi capability committed phải khai policy ID hoặc `unconfined` trước khi bật
   strict mode.

Trong default, host-write-denied giữ workspace read-only; workspace-write cho
sửa workspace đã cấp. Capability execute/stage implement phải được migrate sang
profile có backend phù hợp trước strict flip; không đổi sang unconfined chỉ để
qua gate. Git commit readiness là kiểm tra riêng như §6.3.

Default chưa cần network firewall, secret filtering, macOS/container/remote
backend, generic composition cho mọi tổ hợp control, hoặc đổi tên executor.

### 9.1 Support matrix của default

| Contract surface | Default v1 |
|---|---|
| Mode | `required`, `unconfined`; `preferred` có trong contract nhưng default chưa nhận config này |
| Invocation override | Contract đích giữ shape/partial-order; default v1 từ chối config override, dùng policy ID/capability khác — trừ một override duy nhất, `{ controls: { hostRead: 'blind' } }` (§9.2) |
| `hostWrite` | `deny` qua bwrap, hoặc `allow` khi explicit `unconfined` |
| Write grant | run-output, private-home khi cần; workspace/git-metadata cho workspace-write theo readiness; `workspace-paths` (`access: read-write`, thêm khoá `paths`) cho session head dưới `host-write-denied` |
| Read grant | `executor-credentials` khi policy của dispatch yêu cầu |
| `home` | host mặc định; private resource khi provider cần; home private nếu policy thực sự yêu cầu và đã prove |
| `session`, `workspace` | effective value là `shared`; legacy `isolated/own` được normalize nhưng chưa di dời enforcement ở slice đầu |
| `hostRead` | `allow`, hoặc `blind` (§9.2); request `deny` bị `unsupported` |
| `networkEgress`, `process` | effective value là `allow`, `host`; request `deny/filtered/isolated` bị `unsupported` |
| Resource delivery/collect | host direct/mount; copy/remote/workspace-change chưa hỗ trợ |
| Backend | Linux bwrap; backend khác trả `unsupported` có lý do |

**Grant `workspace-paths`.** `{ resource: 'workspace-paths', access: 'read-write', scope: 'dispatch', paths: [...] }`: mỗi phần tử của `paths` là một đường dẫn tương đối so với root của project (`context.repoRoot`): thư mục được bind ghi riêng, file chỉ ghi qua cửa ghi phía host (dưới đây); phần còn lại của root vẫn chỉ đọc. Shape bị từ chối theo tên khi `paths` rỗng, là đường dẫn tuyệt đối, chứa `..` hoặc ký tự glob; resolver từ chối đường dẫn không tồn tại (`workspace-path-missing`) hoặc là symlink (`confinement-grant-invalid`). Mọi thành phần của đường dẫn, từ root thật của project xuống tới phần tử, phải là chính nó: một symlink ở phần tử hay ở bất kỳ thư mục nào giữa root và nó (ví dụ `docs -> .`, sẽ cấp cả root) bị từ chối `confinement-grant-invalid`. Một phần tử là **thư mục** được `--bind` ghi riêng. Một phần tử là **file** không được bind gì cả, cả nó lẫn thư mục cha: session đọc nó trực tiếp qua bind chỉ đọc của project (nên thấy ngay bản host vừa thay), và chỉ ghi được nó qua cửa ghi phía host `session write` trên request socket của head ([contract](../../../packages/run-supervisor/contracts/head-request.v1.json)): run supervisor của head, ngoài sandbox, kiểm path là tương đối, không có `..`, đúng một phần tử `writes` của grant (`envelope.session.writes`), là file thường và không có symlink ở nó hay ở bất kỳ thư mục nào trên đường từ root, rồi ghi atomic qua cửa durable-file (file tạm cạnh đích, fsync, rename đè, fsync thư mục cha; giữ mode cũ). CLI là `fgos session write <path>` với nội dung mới trên stdin. Vì không có mount nào trong thư mục cha, mọi file anh em (kể cả file host vừa thay bằng Git pull, hay tên mới host vừa tạo) vẫn chỉ đọc trong session. Hai cách cũ đã bỏ: bind riêng một file ghim inode của nó (Git thay file trên host thì session sống lâu đọc nội dung cũ và ghi vào inode đã xoá), và bind ghi thư mục cha rồi bind lại chỉ đọc các anh em (Linux gỡ bind chỉ đọc khi host unlink mount point của nó, nên một anh em bị host thay trở thành ghi được tới khi session khởi động lại; owner chọn cửa ghi 2026-11-18). Chỉ session head dùng grant này; bảng grant theo role nằm ở `packages/session-host/contracts/head-permissions.v1.json`.

**Grant `mailbox-record`.** `{ resource: 'mailbox-record', access: 'read-write', scope: 'dispatch' }` (không có `paths`): bind ghi đúng hai đường dẫn của mailbox project, file lock của dòng `mailbox` trong holder-lock registry (`<fgosDir>/locks/mailbox.lock`, một inode có sẵn, được mở và flock tại chỗ; file lock không bao giờ bị thay) và thư mục runtime `<fgosDir>/runtime/mailbox` (record ghi bằng file tạm + rename trong cùng thư mục; đường dẫn do `packages/mailbox/rust/adapters/src/record/paths.rs` sở hữu). Resolver tạo chúng khi thiếu, từng thành phần một và không bao giờ qua symlink (`mailbox-record-unavailable` khi `.fgos` không nhận); đích là đúng hai đường dẫn thật đó dưới `.fgos` thật: một symlink ở đích hay ở thư mục giữa (`runtime/mailbox -> ..` sẽ cấp cả `.fgos`, `locks/mailbox.lock -> ../config.yaml` sẽ cấp config) bị từ chối `confinement-grant-invalid`; không có phần nào khác của `.fgos` được ghi. `assessBwrap` chỉ nhận grant này cho launch của session head (`assignmentLaunchContext.kind === 'session'`); launch khác bị từ chối theo tên. Head có `mailbox: true` trong grant (`grantOf`) nhận grant này; head đó gửi được và hook của nó drain được hộp thư. Hệ quả đã chấp nhận: head đó ghi được record của mọi phiên trong project. Biến `FGOS_HEAD_REQUEST_SOCKET` trong môi trường head chỉ cho mailbox hook và verb mailbox biết process là một head session attempt (để lấy session của CLI thay cho id attempt); nó không phải ranh giới tin cậy: process cùng user nào cũng đặt được nó, và supervisor tự kiểm pid của bên kết nối trên socket.

**Grant `peer-sessions`.** `{ resource: 'peer-sessions', access: 'read-write', scope: 'dispatch' }` (không có `paths`, `access` khác `read-write` bị từ chối): head giữ **không gian pid của host** (driver bwrap không thêm `--unshare-pid --as-pid-1` khi plan có resource này), thấy các phiên agent khác của máy và tự đăng ký cạnh chúng. Resolver bind lại hai thư mục, **đọc-ghi** (`--bind`), sau mask: thư mục socket phiên của Claude Code (`{claudeSocketBase}/cc-socks`, ở đúng đường dẫn của nó, trong runtime dir bị che) và registry phiên của host (`{home}/.claude/sessions`, giữ `<pid>.json` và `<pid>.<hash>.key` của từng phiên) tại `sessions` dưới thư mục config của head (private home khi launch có, vì `CLAUDE_CONFIG_DIR` trỏ vào đó; không có thì tại chính đường dẫn host); biến chỉ base socket (`XDG_RUNTIME_DIR`, hoặc `CLAUDE_CODE_TMPDIR` khi base không phải runtime dir) được đặt bằng base của host. Thư mục không tồn tại thì không bind (chưa phiên nào chạy, không có ai để gọi); symlink được theo tới thư mục thật. `assessBwrap` chỉ nhận grant này cho launch của session head; worker luôn giữ pid namespace của mình. Head có `peers: true` (`grantOf`, hiện chỉ secretary) nhận grant này. **Vì sao** (chủ dự án quyết 2026-11-18, SendMessage giữa các phiên): trong pid namespace pid của peer đọc thành 0 và `/proc/<pid>` của host không thấy, nên Claude Code không kiểm được peer nào sống và không gửi được. **Lỗ thoát đã chấp nhận (đo 2026-11-18, OPC review):** head có `peers` liệt kê được toàn bộ bảng process của host (`/proc`, 483 process lúc đo) và gửi tín hiệu `kill(2)` tới **mọi process cùng user**, kể cả run supervisor và các agent khác (`kill -0` lên run supervisor thành công); `/proc/<pid>/environ` của process khác vẫn bị từ chối. Đây là nới so với head có pid namespace; chấp nhận riêng cho secretary vì trước hôm nay Miu chạy không nhốt gì, nên vẫn chặt hơn trước. Thiết kế chặt hơn (giữ pid namespace, supervisor trả lời liveness của peer qua head-request socket) là backlog `p-oqs75qwyco`. **Cái head thấy thêm:** mọi process cùng máy (`/proc`, tín hiệu tới process cùng user) và file `.key` của mọi phiên Claude Code của user; khoá đó cho phép head gửi tin vào bất kỳ phiên nào, như chính chủ máy. **Lỗ thoát đã chấp nhận thêm (chủ dự án quyết 2026-11-19, [câu hỏi và trả lời](../../../plans/261118-0947-session-verb-for-agent-sessions/reports/miu-comms-question.md), lựa chọn C rồi A):** vì hai thư mục là đọc-ghi, head **xoá hoặc viết lại được đăng ký (`<pid>.json`), khoá (`.key`) và socket (`<pid>.sock`) của phiên khác**: sửa `messagingSocketPath` để chuyển hướng tin gửi tới phiên đó, xoá khoá hoặc socket để làm phiên đó "offline" (không ai gọi tới được cho tới khi nó khởi động lại), hay cài khoá của mình. Đây là khả năng phá thêm vào, không phải khả năng đọc mới (đọc thì đã có từ grant chỉ-đọc); chấp nhận riêng cho secretary vì nó là head của chính chủ dự án. Nhờ đó Claude Code của head ghi được đăng ký và socket của chính nó vào thư mục host, nên peer thấy head trong `ListAgents` và SendMessage tới head được ([báo cáo khoảng trống](../../../plans/261118-0947-session-verb-for-agent-sessions/reports/miu-comms-gaps.md)). **Cái vẫn bị nhốt:** ghi host (chỉ các đường grant cho phép), mọi kho login khác, runtime dir ngoài `cc-socks` (bus, ssh-agent, gpg-agent, socket của run supervisor), socket herdr; head đăng ký và listen cạnh peer bằng chính Claude Code của nó, nên peer gọi ngược được head; mailbox vẫn là đường vào thứ hai. Thiết kế chặt hơn (`p-oqs75qwyco`) phải lo cả việc công bố đăng ký và socket của head mà không cho head ghi thư mục chung. Kiểm chứng sống 2026-11-19 (phiên đọc-ghi): [báo cáo phase 7d](../../../plans/261118-0947-session-verb-for-agent-sessions/reports/phase-07d.md). Kiểm chứng sống 2026-11-18 (phiên chỉ đọc) (claude 2.1.327 trong shape do code dựng): khởi động bình thường dù hai thư mục chỉ đọc, `ListAgents` thấy peer sống, SendMessage tới một peer tới nơi ([báo cáo](../../../plans/261118-0947-session-verb-for-agent-sessions/reports/phase-07b.md)). Bất biến "namespace rỗng thì cây đã hết" của run supervisor được thay, riêng cho head này, bằng "cây gate nhận nuôi rỗng thì cây đã hết" ([run supervisor spec](../run-supervisor/spec.md), bảng driver).

**Launch context `kind`.** `assignmentLaunchContext` mang một discriminator duy nhất, `kind: 'assignment' | 'session'` (vắng nghĩa là `assignment`). `assignment` giữ nguyên mọi field bắt buộc (run control epoch, digest của dispatch plan và evaluator baseline). `session` (session head) cần `run {runId, assignmentId = head key, attempt}`, `command {launchCommandId}` và `session {role}`, và từ chối nếu có `controlEpoch`, `controlTokenDigest`, `dispatchPlanDigest` hay `evaluatorBaselineDigest`. Một session không có run control vì không có gì để settle, và một head sống duy nhất của persona và tên được rào bằng việc Identity đăng ký role, không phải bằng control epoch.

**`/tmp` của launch (2026-12-13).** Mỗi launch bwrap có `/tmp` riêng trên đĩa, không phải tmpfs trong
RAM: driver bind ghi `<root>/<dispatchId>/tmp` tại `/tmp`, tạo owner-only (0700) và đặt marker như home
tạm (marker bản 2 cho attempt, bản 1 cho dispatch ngoài cửa assignment). `<root>` là `tempRoot` của
backend, không có thì `fgos-confinement` (luật per-uid như root của private home) dưới thư mục cache
của user (`$XDG_CACHE_HOME`, không có thì `~/.cache`). Thư mục bị xoá khi settle (dispatch) hoặc ở
bước finalize-home (attempt; descriptor finalization ghi nó với `resourceId: "private-tmp"`); launch
crash để lại thì orphan sweep tìm thấy, vì root mặc định nằm trong root mặc định của sweep. Vì sao: agent
CLI đặt scratchpad và cả cargo target dưới `/tmp`; một lead đầy 13 GB tmpfs làm host hết RAM.

Việc parser hiểu một field không có nghĩa backend đã support field đó. Default
phải từ chối requirement ngoài matrix thay vì nhận rồi bỏ qua.

### 9.2 `hostRead: blind` — worker mù trước run state của peer

`blind` là giá trị thứ ba của trục `hostRead` (`deny > blind > allow`): host vẫn đọc được,
trừ run state của các dispatch khác và phiên agent đang sống. Runner gửi nó như một override
chỉ-thu-hẹp qua slot `override` của request (Unit mang `blind: true`, mọi vai của Unit đó đều
mù); built-in policy không đổi, không có policy ID mới. Mặc định tắt: argv của dispatch không
`blind` giữ nguyên từng byte khi host không có machine-private root nào (§9.3); khi có, argv chỉ
thêm các mask của §9.3 và không thêm gì khác.

Với `blind`, driver bwrap giữ `--ro-bind / /` và thêm, theo đúng thứ tự: `--unshare-pid` (ẩn
`/proc/<pid>/cmdline` của tiến trình khác); `--tmpfs` che từng *hidden root* đang tồn tại;
`--ro-bind` thư mục của chính dispatch (round dir `<assignments>/<unit run>/<role>/<round>`,
hoặc run dir nếu không có assignment) chỉ-đọc; các mount nằm dưới mask (outbox ghi được, private
home); cuối cùng `--remount-ro` trên các mask. Hidden root là dữ liệu của contract
(`BLIND_HIDDEN_ROOTS`), không phải code của driver: `{fgosDir}/assignments`,
`{fgosDir}/workflow-runs`, `{fgosDir}/dispatch-runs` của project dispatch đang chạy,
`{fgosDir}/runtime/mailbox` (record thư của các phiên agent đang sống; chỉ bước launch blind tạo
nó, mode 0700, khi chưa có và `.fgos` đã tồn tại, để mask không phụ thuộc bên nào khởi động
trước; phép tra hidden root và phép kiểm tra handoff ref không tạo gì; `.fgos` không nhận được
thư mục (chỉ-đọc, của người khác, `runtime` là file) thì bỏ qua, root vắng mặt thì không có gì để
che; xem `docs/platform/agent-mailbox/spec.md` §8 mục 6), và confinement temp
root (private home của dispatch khác, chứa transcript agent). Socket của herdr
từng nằm trong danh sách này; từ 2026-10-24 nó là machine-private (§9.3), che với mọi dispatch.
Resource `hidden-root` và `own-assignment` đi vào plan/attestation; attestation ghi thêm
`requested.override`, `effectiveControls.hostRead: blind` và `hiddenRoots`.

Vì sao như vậy: (1) chỉ che run state của peer và record mailbox chứ không che cả `.fgos`, vì `.fgos` có file
tracked (config, events) — che cả thư mục làm chúng hiện thành "đã xoá" trong trạng thái checkout,
và worker ghi được workspace có thể commit việc xoá đó; (2) `--unshare-pid` vì không có nó worker
đọc được cmdline của tiến trình anh em; (3) socket herdr bị che vì `--ro-bind / /` vẫn cho
`connect()`, tức worker có thể `pane read` pane của anh em (nay che cho mọi dispatch, §9.3). Blind chỉ dùng được khi cái
worker *được trao* nằm sẵn trong thư mục của chính nó, nên với Unit `blind` resolver hand-off
(`resolve_inputs`, `packages/execution/engine/src/unit_run/handoff.rs`) không giao đường dẫn gốc: mọi input
`unit-run:`, `gate-answer:` và mọi ref nằm trong hidden root được chép nguyên byte (kiểm lại sha256
lúc chép; nguồn đã đổi sau settle thì từ chối `report-changed-after-settle`) vào `inputs/` của
*round dir của chính vai đó* (`<round>/inputs/<tên>`), vô điều kiện, không cần `anonymizeInputs`; tên
trung tính `seat-A...` cho input `unit-run:` khi `anonymizeInputs` bật, tên cố định `<n>-<vai>-r<vòng>`
hoặc `<n>-gate-<bước>` nếu không. Mỗi vai một bản riêng (không chia sẻ giữa các vai của Unit), nên
chỉ vai đó đọc được; danh sách ref của vai là các bản chép. `unit.json` giữ `resolvedInputs` (ref
đọc được tại chỗ) và `inputMap` (nguồn, tên, sha256); resume dùng lại bản chép đã có, fallback chép
lại vào round dir của lần thử mới. Synthesizer của pattern `panel` nhận report của panelist theo
đúng cách đó. `blind-ref-hidden` chỉ còn cho ref không chép được.

Canary sống (2026-10-05, mỗi họ executor một Unit blind chỉ-đọc, input `unit-run:`, và đường dẫn
tuyệt đối tới report nguồn): claude (herdr), codex (herdr và cli bwrap), xai (pi herdr), glm và
deepseek (pi cli bwrap) đều đọc bản chép, gặp `ENOENT` ở nguồn và chỉ thấy chuỗi của chính mình
trong `.fgos/assignments`. Dưới `--unshare-pid` và mask thư mục socket herdr, herdr vẫn nhận ra agent
trong pane (`agentKnownToHerdr: detected`, trạng thái `unknown` → `working` → `idle`/kết thúc), nên
mask và `--unshare-pid` giữ nguyên. agy chưa chứng minh được: `agy-herdr-bwrap` hỏng cả khi không blind
(`foreground process ... does not match prepared command argv`), `agy-cli-bwrap` dừng vì hết quota
của tài khoản.
Cập nhật 2026-11-17 (D-ADR0078 (gemini runs through agy again)): agy đã được chứng minh lại. `agy-cli-bwrap` (`unit-run-1794892920619-ac12c197`) chạy qua bwrap và `agy-herdr-bwrap` (`unit-run-1794893680782-5d63ef4f`) chạy trong pane herdr, cả hai trên tài khoản tetnu; cả hai invocation truyền `--settings` của phiên với `toolPermission: always-proceed` và danh sách deny, nếu không pane dừng ở lời nhắc duyệt lệnh (`unit-run-1794892958472-fcb91107`). Dòng trên là kết quả của canary 2026-10-05, giữ nguyên như lịch sử.

Dispatch `blind` bị **từ chối, không bao giờ chạy không-blind**, với lý do có tên, trước khi
spawn: `blind-requires-confinement` (mode không phải `required`/không có policy),
`blind-in-process` (Agent tool/inline không có sandbox quanh worker; `bind()` cũng không chọn nó),
`blind-hides-workspace` (cwd hoặc repo root nằm trong hidden root), `blind-ref-hidden` (context
ref nằm trong hidden root ngoài thư mục của chính dispatch), `confinement-backend-missing` /
`confinement-backend-disabled` (không có bwrap), `confinement-probe-failed` (probe chưa tươi hoặc
không qua). Probe `peer-run-hidden` (thứ mười, chỉ cho dispatch blind; fingerprint và cache riêng)
dựng argv từ chính host op `prepare-confinement` (driver bwrap của Rust, dựng argv mà không launch; trong
Node là `prepareConfinementInHost`): worker không đọc được report của peer, home của peer, cmdline
của tiến trình anh em, nhưng đọc được thư mục của mình (chỉ-đọc) và ghi được outbox; falsifier bỏ
mask thì phải đọc được file peer. `fgos doctor` báo `blind-read: pass | fail |
backend-unsupported` (check `confinement-blind-read`). Giới hạn còn mở: transcript agent của Lead
trong host home, `.fgos/secrets.local.env` và project khác (bí mật, không phải mù), và mạng
localhost. Thư mục riêng của máy (`~/.fgos/private`) không còn nằm trong giới hạn này: §9.3 che nó
với mọi dispatch, blind hay không. Một file đơn lẻ trong thư mục project (như
`.fgos/secrets.local.env`) vẫn chưa được che: §9.3 chỉ che thư mục.

### 9.3 Machine-private roots — thư mục riêng của máy, che với mọi worker

Một số thư mục host giữ file riêng của máy mà không worker nào cần: runner chạy ngoài sandbox,
tự đọc file, tự lease rồi chỉ giao cho worker đúng thứ nó được cấp. `MACHINE_PRIVATE_ROOTS`
(`packages/execution/engine/src/confinement/policy/roots.rs`, cạnh `BLIND_HIDDEN_ROOTS`) là danh sách các thư
mục đó. Danh sách là dữ liệu của contract, không phải code của driver. Các mục:

- `{home}/.fgos/private` (`{home}` là home của user host, không phải private home của một
  dispatch; thư mục này giữ `accounts.yaml` và `gateway-token`, xem
  `docs/platform/config/spec.md` §9).
- `{claudeSocketBase}/cc-socks` (`{claudeSocketBase}` là chỗ Claude Code đặt thư mục socket, theo
  đúng thứ tự của nó: `$XDG_RUNTIME_DIR` khi là đường dẫn tuyệt đối, nếu không thì
  `$CLAUDE_CODE_TMPDIR`, nếu không thì thư mục tạm `TMPDIR`/`TMP`/`TEMP`/`/tmp`; hàm
  `resolveClaudeSocketBase`, đọc runtime dir qua đúng một cửa `userRuntimeDir` của
  `userRuntimeDir` của addon đồng bộ (cửa Node `src/native/execution-door.mjs` (deleted after a28dd8a668) đã xoá), bọc
  `packages/run-supervisor/rust/src/controller/runtime_dir.rs`, cửa mà `resolveRuntimeSocketDir`
  cũng dùng). Claude Code
  giữ ở đây một control socket cho mỗi phiên đang mở (`<pid>.sock`). Đo trên Claude Code 2.1.309: một
  tiến trình cùng user ghi byte thô vào socket đó, không `from_mode`, thì một phiên ở chế độ
  permission mặc định và không có `crossSessionInbound` nhận lời ghi như tin nhắn vai user, không
  hỏi gì, và bắt đầu một lượt sau khoảng 1,25 giây. Trước mục này, `--ro-bind / /` vẫn cho worker
  bị confine `connect()` tới socket đó dưới mọi built-in policy và dưới `blind` (probe
  `machine-private-hidden` với falsifier bỏ mask đo đúng điều này), tức worker lái được phiên
  Claude đang mở của chủ máy. Worker không cần thư mục này: dưới `--ro-bind / /` một Claude Code
  chạy trong sandbox vốn đã không tạo được socket của mình ở đó (`EROFS`), và sau mask vẫn đúng như
  vậy. Khi `$XDG_RUNTIME_DIR` có mặt, `cc-socks` nằm trong runtime dir và mask của mục
  `{runtimeDir}` (dưới) che nó; resolver chỉ giữ root ngoài cùng, nên không che hai lần. Mục này
  đứng riêng khi Claude Code dùng base dự phòng (`$CLAUDE_CODE_TMPDIR`, thư mục tạm).
  **Tạo trước khi resolve** (chỉ khi base nằm ngoài runtime dir; trong runtime dir thì mask của
  runtime dir đã che thư mục xuất hiện sau): thiếu `cc-socks` thì resolver tạo nó mode 0700
  (`ensureSessionSocketDir`) trước khi tính các root, nên thư mục luôn có mặt, và bị che, từ lúc
  launch; nếu không, phiên Claude đầu tiên mở *sau* khi worker chạy sẽ tạo thư mục mới mà worker
  thấy được (bind mount chia sẻ cây thư mục với host). Chỉ tạo khi base là thư mục thật (không phải
  symlink) của chính user; base thiếu hoặc của người khác thì bỏ qua (Claude Code cũng không bind
  được ở đó). Một mục đã có không bao giờ bị đổi mode hay owner. Claude Code nhận thư mục 0700 sẵn có
  của user mình.
- `{runtimeDir}` (2026-10-24): cả user runtime dir (`runtimeDirForMask`): `$XDG_RUNTIME_DIR` khi là
  đường dẫn tuyệt đối, đọc qua cửa duy nhất `userRuntimeDir`; không có biến thì thư mục logind giữ
  cho user, `/run/user/<uid>`, khi nó là thư mục thật (không phải symlink) của chính user, mode 0700
  (runner chạy từ cron, `su`, unit dịch vụ có env đã lọc vẫn nằm cạnh bus và agent của user ở đó);
  không có cả hai thì bỏ qua mục. Fallback nằm ở resolver mask, không ở `userRuntimeDir`: thư mục
  socket của run supervisor (`resolveRuntimeSocketDir`, dự phòng `/tmp/fgos-<uid>`, đã bị `/tmp`
  riêng của launch thay) và base socket của Claude Code đi theo đúng biến như chương trình bind ở đó.
  Root `/` (vd. `XDG_RUNTIME_DIR=/`) che mọi thứ: resolver chỉ giữ nó, và workspace bị từ chối
  `machine-private-hides-workspace` trước khi chạy. Ở đó listen: systemd user manager
  (`systemd/private`; `systemd-run --user` chạy lệnh ngoài sandbox), session bus (`bus`, kèm secret
  service `org.freedesktop.secrets`), ssh-agent (`openssh_agent`), gpg-agent (`gnupg/S.gpg-agent*`),
  keyring (`keyring/control`), pipewire/pulse, `cc-socks` của Claude Code và `fgos/` của run
  supervisor (GO socket của từng attempt terminal). **Bind lại đúng một thứ**: launch terminal của
  một attempt được `--ro-bind` lại GO socket mà gate của nó dial (giá trị `--go-socket` trong
  `gateCommand`, socket supervisor đã listen trước khi pane chạy launcher), sau các mask và trước
  `--remount-ro`; không bao giờ bind thư mục `fgos/` (thư mục đó giữ socket của mọi attempt).
  `--go-socket` không nằm thẳng trong `resolveRuntimeSocketDir()` thì prepare từ chối
  `go-socket-outside-runtime-socket-dir`, không bind. Một head session còn được `--ro-bind` lại đúng một socket nữa,
  `requestSocket` của request (request socket của run supervisor, cùng kiểm tra và cùng mã từ chối), và head có grant
  `peer-sessions` được `--bind` (đọc-ghi) lại thư mục `cc-socks` (§9.1, grant `peer-sessions`). Launch direct không cần gì: kênh GO là
  descriptor kế thừa. Gate binary chỉ được bind lại từ `/tmp` khi là đường dẫn tuyệt đối; tên trần
  được tìm trên `PATH` trong sandbox, không bao giờ cạnh cwd.
- `{home}/.config/herdr`, `{xdgConfigHome}/herdr` và `{herdrSocketDir}` (2026-10-24, trước đó chỉ
  che cho `blind`, §9.2): thư mục của herdr giữ socket API của session mặc định (`herdr.sock`) và
  `sessions/<tên>/herdr.sock` của mọi session khác (đúng layout driver herdr của terminal-control đọc,
  `session_socket` trong `packages/terminal-control/rust/src/driver/herdr.rs`, test ghim hai bên
  cùng tên). Đo với herdr 0.9.1 (`herdr status server --json` với HOME giả, không đụng server thật):
  `$XDG_CONFIG_HOME` (tuyệt đối) dời socket sang `$XDG_CONFIG_HOME/herdr/herdr.sock`, nên mục đó
  cũng được che; `HERDR_CONFIG_PATH` chỉ dời file config, socket vẫn ở `~/.config/herdr`. Driver
  herdr của terminal-control chưa theo `$XDG_CONFIG_HOME` (việc riêng). `{herdrSocketDir}` là thư mục
  của `$HERDR_SOCKET_PATH` của chính runner khi nó nằm nơi khác; thư mục đó mà là home, thư mục config,
  `/tmp` hay tổ tiên của chúng (vd. `~/herdr.sock`, `/tmp/herdr.sock`, giá trị có `/` cuối) thì resolver
  từ chối `herdr-socket-dir-too-broad`: che cả nó sẽ che quá nhiều, và mask chỉ che thư mục. Worker `connect()` được tới đó thì `herdr pane run|send-text|send-keys` chạy lệnh hay gõ vào
  bất kỳ pane nào của session, kể cả shell và phiên Claude của chủ máy. Resolver không còn hỏi
  route terminal-control (lệnh đó gọi `herdr status server` tới server đang chạy) và không còn từ
  chối khi route không trả lời: không có herdr thì không có gì để che.
- `{loginStore}` (2026-11-06): mọi thư mục login của máy (`machineLoginStores`): mỗi store của account
  inventory (`runner.llmAccounts`, nguồn account duy nhất), mở rộng `~`/`${HOME}`
  như lease; home login mặc định của từng agent CLI (`~/.codex`, `~/.pi/agent`, `~/.omp/agent`,
  `~/.claude`, `~/.gemini`) cùng giá trị biến home của nó trong env runner (`CODEX_HOME`,
  `PI_CODING_AGENT_DIR`, `CLAUDE_CONFIG_DIR`); và giá trị `credentialStore.homeEnv` của mỗi executor
  trong config mà lease đọc (của project khi có). Worker nhận bản chép đúng login được lease trong
  private home của nó, nên mọi store tại chỗ là login nó không được đọc. Một launch không khai
  `credentialStore` (đọc login của chính CLI tại chỗ, vd. pane claude không confine, quyết định
  HARDEN 66) giữ các home của chính CLI đó. Store là đường dẫn tương đối hoặc file bị từ chối
  `login-store-not-a-directory`, là home hay tổ tiên của home bị từ chối `login-store-is-home`, config
  không đọc được bị từ chối `login-store-inventory-unreadable`: từ chối theo tên, không bỏ qua.
  Chương trình mà launch chạy nằm trong một home bị che (pi tự cài trong `~/.pi/agent/bin`, codex
  trong `<CODEX_HOME>/packages/standalone/current`) thì các thư mục cài đặt có thật của root đó trong
  danh sách cố định `bin`, `install`, `packages` (`CLI_INSTALL_SUBTREES`) được `--ro-bind` lại sau mask
  (resource `launch-program`); không thư mục nào trong ba thư mục đó chứa chương trình thì chỉ file
  đó. Thư mục mà real path là hoặc chứa một root bị che không bao giờ được bind lại; file login
  (`auth.json`, `config.toml`, kho SQLite) vẫn bị che (`ba4925e54`; từ `9c35308d9` tới bản sửa này
  pane pi và codex bị confine không khởi động được vì launcher của chúng đọc thư mục cài đặt bên
  cạnh).
- `{confinementRoot}` (2026-11-06): mọi root chứa private home (`credentialScanRoots`: temp root mặc
  định, `tempRoot` và `privateHomeRoot` của mỗi backend đăng ký, cùng root của chính backend), tức
  home của dispatch anh em và record host `attempt-home.json` cạnh mỗi home. Trước đó root chỉ bị che
  khi `blind` hoặc khi nằm dưới `/tmp`. Home của chính dispatch được bind lại sau mask (thứ tự của
  §9.2: mount ngoài vùng che, mask, mount trong vùng che, `--remount-ro`). Một root nằm trong một
  mount ghi được bị từ chối `confinement-root-in-writable-grant`.

**Lịch sử quyết định — login store phải thật sự bị che (chủ dự án duyệt, 2026-12-25).** Một worker bị confine
không đọc được kho login CLI nào của máy; nó chỉ giữ bản chép của đúng login được cấp. Áp cho worker và head bị
confine. Đo cùng ngày: các kho login vẫn đọc được trong sandbox, vì bản port sang Rust không còn điền các fact của
máy vào input của resolver (mặc định đó nằm ở resolver Node cũ): driver bwrap không gửi `loginStores`,
`confinementRoots`, `xdgRuntimeDir`, `claudeSocketBase`, `xdgConfigHome`, `herdrSocketPath`, nên các mask
`{loginStore}`, `{confinementRoot}`, `{runtimeDir}` không tồn tại ở launch thật, trong khi probe
`machine-private-hidden` truyền thẳng các field đó nên vẫn xanh. Nay driver (`machine_facts`,
`driver/bwrap.rs`) điền chúng cho mọi launch; proof sở hữu đi từ env qua driver tới bwrap thật
(`a_launch_masks_every_login_store_of_the_machine_and_keeps_only_its_leased_copy`). Cùng đợt, ngoài inventory và
home mặc định, `{loginStore}` gồm các thư mục kho theo account khai bằng dữ liệu trong `accounts/login_homes.rs`
(`ACCOUNT_STORE_PARENTS`: `~/.pi/accounts`, `~/.omp/profiles`, `~/.agy-homes`; `ACCOUNT_STORE_PREFIXES`:
`~/.codex-*`, `~/.claude-*`), kể cả store không còn config nào nêu tên. Thư mục không tồn tại thì bỏ qua.
Giới hạn còn lại: file đơn lẻ (`~/.claude.json`), `~/.ssh`, `~/.config/gh`, và store nằm ngoài các chỗ kể trên mà
config không khai.

**Đo trước khi đổi (2026-10-24, bwrap thật, socket giả đang listen trong runtime dir và home giả,
không đụng socket thật của chủ máy).** Trước thay đổi, dưới cả hai built-in policy, blind hay
không, launch direct hay terminal, worker `connect()` được tới `systemd/private`, `bus`,
`openssh_agent`, `gnupg/S.gpg-agent`, `keyring/control`, `pipewire-0` và GO socket của attempt
*khác* trong `fgos/`; socket herdr (mặc định và session có tên) tới được khi không blind; chỉ
`cc-socks` bị che. Sau thay đổi: tất cả `ENOENT`, chỉ GO socket của chính attempt terminal còn
`connect` được. **Worker cần gì (bằng chứng):** (1) run supervisor: chỉ gate dial GO socket, một
lần, trước khi agent chạy; supervisor đóng listener và xoá đường dẫn ngay sau khi nhận gate
(`packages/run-supervisor/rust/src/supervise/terminal.rs`, `accept_gate` rồi `close`), direct
dùng socketpair; test e2e `terminal-cutover` (fgos run thật trong pane, bwrap thật) vẫn qua với
bind-back. (2) herdr: chỉ phía host (supervisor qua route terminal-control) nói với herdr; canary
2026-10-05 (§9.2) chạy claude, codex, pi trong pane herdr với thư mục socket herdr bị che, herdr
vẫn nhận ra agent và run settle, nên worker không cần socket herdr; hook tích hợp trạng thái của
herdr trong agent chỉ mất đường báo, herdr vẫn nhận theo màn hình. (3) Codex: phiên chạy
`--no-daemon` (§13.3), daemon nếu có nằm dưới `CODEX_HOME`, không trong runtime dir; `codex`,
`claude`, `omp`, `agy`, `gh`, `git --version` khởi động bình thường dưới mask (runtime dir rỗng,
chỉ-đọc). (4) D-Bus: không worker CLI nào của fgOS cần; dưới `--ro-bind / /` runtime dir vốn đã
chỉ-đọc nên không CLI nào tạo được socket ở đó trước thay đổi này. Một CLI muốn đọc login từ secret
service qua bus (vd. `gh` cấu hình keyring) nay không thấy bus: login của worker đến từ store được
chép vào private home (§13.1), không từ keyring của chủ máy.

**Không che `~/.ssh` và `~/.config/gh`: seat bị confine được bảo dùng (đọc text 2026-12-23).** Text nạp cho seat
bị confine bảo nó chạy `gh` (luật AgentKit `development-rules`, các skill `ak-*` cài trên máy), và một reference của
skill `ak-devops` bảo chạy `gcloud compute ssh`. Chưa đo một lần chạy thật nào của `gh` hay `ssh` trong cage. Chừng
nào còn một trong hai chỗ được bảo dùng thì không thư mục nào vào
danh sách, kể cả `{xdgConfigHome}/gh`; đây là nợ có tên. Danh sách được biên dịch vào engine, nên quyết định
này áp cho worker bị confine của mọi project fgOS chạy. Từng chỗ dùng và phần chưa kiểm:
`plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/research-261223-0904-git-credential-use.md`.

Config và Secrets chỉ *khai đường dẫn của mình*; việc che thuộc về Confinement Authority. Muốn che
thêm một thư mục thì thêm một mục vào danh sách và một case vào probe, không thêm cơ chế.

- **Che với mọi dispatch có mount view**, bất kể `hostRead` (`allow` hoặc `blind`; `deny` vẫn
  `unsupported`, §9.1). Khác §9.2: không cần `blind`, và không phụ thuộc policy.
- **Cơ chế đã có, không thêm cơ chế mới.** Mỗi root tồn tại trên host thành một resource
  `hidden-root` (cùng loại với §9.2, đánh dấu `machinePrivate`); driver bwrap che bằng `--tmpfs`
  lên thư mục rồi `--remount-ro` ở cuối, sau các mount và sau `bindAttemptFiles`. Không có file
  mask: mỗi mục trong danh sách là một thư mục.
- **Root không tồn tại trên host lúc launch thì bị bỏ qua** (không có gì để che); bước setup tạo
  thư mục chạy trước mọi dispatch (giới hạn có tên: một dispatch chạy trước setup không thấy mask,
  và thư mục chưa có thì cũng chưa có gì để lộ). Riêng `cc-socks` được resolver tạo trước (xem mục
  trên), vì thư mục đó xuất hiện cùng phiên Claude, không qua setup.
- **Từ chối trước khi spawn**: workspace, cwd, repo root hoặc bất kỳ mount được cấp nào nằm trong
  một machine-private root bị từ chối với `machine-private-hides-workspace`, cho mọi request bị
  confine (mask sẽ che mất chính thứ worker được cấp). Từ chối, không bao giờ chạy mà không che.
- **Attestation** ghi các root đó trong `hiddenRoots` (field của §9.2); `effectiveControls.hostRead`
  vẫn là giá trị của policy (`allow`), nên `hiddenRoots` mới là chỗ nói chính xác điều gì được che.
- **Dấu báo "đang bị confine"**: driver bwrap đặt biến môi trường `FGOS_CONFINED=1` cho mọi worker
  (một dòng `--setenv`, hằng `CONFINED_MARKER_ENV` trong `packages/execution/engine/src/confinement/driver/bwrap.rs`); Config đọc nó để biết
  session đang confine (`session_class`, `packages/config/rust/src/session.rs`, hằng cùng tên được
  test ghim bằng nhau) và từ chối lịch sự thay vì để lệnh vỡ trên file thiếu. Đây là thông tin cho
  session, **không phải ranh giới bảo mật**: worker tự bỏ được biến này, và khi đó chỉ mất lời từ
  chối lịch sự; không hành vi nào bảo vệ dữ liệu dựa vào nó, ranh giới là sandbox (mask ở trên).
  Probe `machine-private-hidden` khẳng định worker thật thấy biến này.
- **Probe `machine-private-hidden`** (thuộc bộ probe chuẩn, không chỉ dispatch blind): dưới từng
  built-in policy (`host-write-denied`, `workspace-write`), với launch direct và terminal, worker
  không đọc được file đặt trong một `{home}/.fgos/private` giả dựng (`ENOENT`, thư mục rỗng), không
  `connect()` được tới các unix socket đang listen trong một runtime dir giả dựng (`systemd/private`,
  `bus`, `openssh_agent`, GO socket của attempt khác trong `fgos/`), trong một base Claude ngoài
  runtime dir (`cc-socks/4242.sock`) và trong `{home}/.config/herdr/herdr.sock`; launch terminal vẫn
  `connect` được GO socket của chính nó; vẫn ghi được outbox, workspace cư xử đúng policy; dispatch
  blind chạy thêm cùng các case dưới `hostRead: blind`. Argv đi qua host op `prepare-confinement` với resource
  do chính resolver sinh ra. Falsifier (`MACHINE_PRIVATE_FALSIFIERS`): bỏ mọi mask thì worker phải
  tới được tất cả; mỗi falsifier có tên (`private`, `runtime-dir`, `session-sockets`, `herdr`) bỏ
  đúng một mask và worker phải tới được đúng thứ mask đó che, mọi thứ khác vẫn `ENOENT`, nên mỗi
  điều kiện có bằng chứng riêng; `own-socket` cho gate terminal không nêu GO socket nào, và worker
  không được tới socket của chính nó. Fingerprint probe mang digest của danh sách (`machinePrivate`), nên mọi proof cũ
  hết hạn đúng một lần và được chạy lại ở lần spawn bắt buộc kế tiếp (§6.6).

Giới hạn: chỉ thư mục (file đơn lẻ như `.fgos/secrets.local.env` chưa được che, xem §9.2 cuối);
host xoá rồi tạo lại một thư mục đang bị che thì mất mask (kernel tháo tmpfs khỏi dentry đã xoá):
logind xoá `/run/user/<uid>` khi user đăng xuất phiên cuối, và tmpfs mới ở lần đăng nhập sau đi vào
sandbox không có mask, nên worker sống qua một lần đăng xuất lại thấy `cc-socks`; base mà runner và
phiên Claude thấy khác nhau (`XDG_RUNTIME_DIR` khác nhau, hoặc không có `XDG_RUNTIME_DIR` và
`TMPDIR` của hai bên khác nhau) và socket đặt bằng `--messaging-socket-path` nằm ngoài mục này;
`/tmp` thì đã bị `/tmp` riêng của launch che sẵn; điều này cũng đúng cho cả runtime dir: logind tạo lại
`/run/user/<uid>` sau lần đăng xuất cuối thì worker sống qua đó thấy runtime dir mới không mask;
runtime dir của runner khác của phiên (khác `XDG_RUNTIME_DIR`) thì chỉ thư mục runner thấy bị che;
server herdr chạy với `XDG_CONFIG_HOME` khác của runner (và không qua `$HERDR_SOCKET_PATH` của
runner) thì nằm ngoài mục này; `~/.config/herdr` chưa có lúc launch
(herdr cài sau) thì không được tạo trước; socket abstract namespace (X11 `@/tmp/.X11-unix/X*`, vì
không có `--unshare-net`) và cổng TCP localhost vẫn tới được (backlog `p-x4qeqdvfl5`); `TMPDIR` nằm trong runtime dir thì
private home bị từ chối `machine-private-hides-workspace` (từ chối, không chạy mà không che);
socket app-server daemon của Codex nằm dưới `CODEX_HOME` của private home;
chỉ chặn đọc qua mount view của worker bị confine (một agent tương tác không confine chạy với tư
cách user và đọc được mọi thứ user đọc được, xem Secrets §7.3); và không che khỏi chính runner,
nơi duy nhất cần đọc các file này.

### 9.4 Toolchain cache — cargo và rustup của chủ máy, chỉ đọc

Một private `HOME` không có toolchain. Đo 2026-11-27 trong một phiên bị confine: unit chạy bằng
home riêng (invocation có `homeEnv: HOME`, vd. agy) thấy `~/.cargo` và `~/.rustup` trống, nên
rustup tự đi tải toolchain (`info: syncing channel updates for 1.99.0`) và cargo đứng chờ vô hạn ở
lời nhắc credential của dependency git riêng tư `pkm` (`git = "https://github.com/vantt/pkm"`
trong `Cargo.lock`, thêm bởi `fafdc2d101`, chuyển sang tag v0.7.1 bởi `acb2a6efa7`). Hai unit treo 22-25 phút ngày 2026-11-26/27 (backlog
`p-ymhj4xcf6x`). Unit giữ `HOME` thật (claude, riêng tư hoá `CLAUDE_CONFIG_DIR` thay vì `HOME`)
thì thấy `~/.cargo` thật chỉ đọc qua `--ro-bind / /`; unit có home riêng thì không thấy gì. Trước
mục này không code nào trên cửa sống truyền toolchain vào home của unit.

Resolver thêm resource `toolchain-cache` **không cần grant** (cùng loại với `launch-program`): nó
là dữ kiện của host, không phải thứ ai xin. Ba mục:

- **cargo home**: `$CARGO_HOME` của tiến trình host khi là đường dẫn tuyệt đối, nếu không
  `<home>/.cargo`.
- **rustup home**: `$RUSTUP_HOME` của tiến trình host khi là đường dẫn tuyệt đối, nếu không
  `<home>/.rustup`.
- **ort cache**: `<home>/.cache/ort.pyke.io`, nơi `ort-sys` giải nén sẵn ONNX Runtime; chỉ mount
  khi có **đúng một** thư mục lib `dfbin/<target-triple>/<hash>`, và biến `ORT_LIB_PATH` trỏ vào
  đúng thư mục đó (vì sao, xem đoạn "Vì sao phải chỉ `ORT_LIB_PATH`" ngay dưới).

`<home>` là `home_dir` của resolver input, home của user host, không bao giờ là private home của
một dispatch. Mỗi thư mục chỉ được resolve khi nó tồn tại, là thư mục, và nằm ngoài mọi
machine-private root (§9.3) lẫn mọi confinement root; không qua phép thử đó thì không có mount và
không có biến. Host không có Rust thì không nhận gì. Không có thư mục ort, hoặc có từ hai thư mục
lib trở lên (resolver không biết launch build cho target nào), thì không có mount ort và không có
`ORT_LIB_PATH`. Đường dẫn được canonicalize qua cửa real-path
sẵn có rồi `--ro-bind` **trên chính đường dẫn của nó**: bind chỉ đọc tường minh, không chỉ dựa vào
`--ro-bind / /`, để cache vẫn chỉ đọc dưới một grant ghi được mà đường dẫn chứa nó. Resolver
xếp các resource toolchain-cache sau mọi mount grant và sau các bind-back của launch-program; driver bwrap
materialize mount theo đúng thứ tự resolver, nên `--ro-bind` tường minh đứng sau mọi grant ghi được trên
thư mục cha. Nó không thuộc nhóm bind-back bị che.

Biến đi kèm resource, nên host hay golden vector không có hai thư mục giữ argv và env nguyên từng
byte: cargo home đặt `CARGO_HOME=<path>`, `CARGO_NET_OFFLINE=true` và `GIT_TERMINAL_PROMPT=0`;
rustup home đặt `RUSTUP_HOME=<path>`; ort cache đặt `ORT_LIB_PATH=<path>` trỏ vào thư mục lib
`dfbin/<target-triple>/<hash>` của nó. Biến áp cho mọi launch bị confine bất kể `homeEnv`, vì một
unit giữ `HOME` thật với cargo online và cache chỉ đọc vẫn sẽ đi fetch revision thiếu.
`CARGO_NET_OFFLINE` và `GIT_TERMINAL_PROMPT` là một phần contract env của worker
(`packages/run-supervisor/contracts/worker-env-allowlist.v1.json`), như `FGOS_CONFINED`;
`CARGO_HOME` và `RUSTUP_HOME` đã có trong danh sách đó.

**Đo (2026-11-27, trong một phiên bị confine).** Private `HOME`, với `CARGO_HOME` và `RUSTUP_HOME`
trỏ vào hai thư mục thật và chỉ đọc, `CARGO_NET_OFFLINE=true`, `GIT_TERMINAL_PROMPT=0`:
`cargo fetch --locked` thoát 0 trong 0,1 s, và `cargo check -p fgos-agent-context-engine --locked`
biên dịch `pkm-core v0.7.1 (…pkm?tag=v0.7.1#e4ff89bb)` xong trong 8,9 s. Một cargo home chỉ đọc
là đủ: lock `.package-cache` và `.global-cache` không cần ghi. Cùng thiết lập với `CARGO_HOME`
rỗng: thoát 101 sau 0,04 s với `failed to get pkm-core … unable to update
https://github.com/vantt/pkm?tag=v0.7.1#e4ff89bb … you are in the offline mode (--offline)`.

**Vì sao phải chỉ `ORT_LIB_PATH` (đo 2026-11-28, live check release 460a9af0).** Live check đầu tiên
biên dịch `pkm-core` offline được và từ chối cache rỗng trong 0,05 s, nhưng
`cargo test -p fgos-agent-context-engine --locked --no-run` thoát 101: `ort-sys` 2.0.0-rc.15 đọc
`CARGO_NET_OFFLINE` là "skip download", bỏ qua bước tải, rồi **không link** bản prebuilt nó đã cache
sẵn dưới `<home>/.cache/ort.pyke.io` (`dfbin/<target-triple>/<hash>/libonnxruntime.a`). Đo tiếp:
`CARGO_NET_OFFLINE=true` cùng `ORT_LIB_PATH=<đúng thư mục dfbin/<triple>/<hash> đó>` thì link được và
pass. Vì vậy mục ort của resource bind chỉ đọc cache đó **và** đặt `ORT_LIB_PATH` vào thư mục lib duy
nhất; `ort-sys` đọc biến này trước nên không phải tự đi tìm. Đây không phải nới lỏng quyết định 3
(offline, từ chối có tên): cargo vẫn offline, chỉ đường link của ort được chỉ đúng chỗ.

**Thiếu revision trong cache.** Unit thấy đúng lỗi offline của cargo, nêu tên dependency, URL,
revision và chế độ offline; fgOS không bọc thêm lời nào. Cách khắc phục: người chạy ngoài sandbox
(chủ máy, hoặc lead:SUPERVISOR) chạy `cargo fetch --locked` trong checkout để làm đầy cache rồi
chạy lại unit. Một unit tự thêm crate mới vào `Cargo.toml` vì vậy cần lần fetch đó trước: nó không
tự fetch được, đúng phi mục tiêu "unit không có credential" và "không gì ghi vào cache thật của
chủ máy".

**Lịch sử quyết định:** 2026-12-08, thư mục cargo của head có ngân sách `cleanup.headTargetBudgetGb` và `--reap`
giữ nó thay vì xoá cả thư mục: reap từng xoá cả cây build ấm của role (khoảng 46 GB nguội) sau mỗi lần dọn, còn
ngân sách chặn việc đĩa đầy mà không làm mất cây ấm; không thêm cơ chế dọn mới (cùng cửa `worktree targets` của
seat/land/release). 2026-11-27, owner order (P0, product mechanism): confined units compile the
workspace offline from the owner's read-only cargo/rustup cache; no credentials, no vendoring
(`ds-wfukp6t6mi`, `p-ymhj4xcf6x`). 2026-11-28, owner answer `q-wvelmdqfga` option A: resource
`toolchain-cache` bind thêm `<home>/.cache/ort.pyke.io` chỉ đọc và đặt `ORT_LIB_PATH` vào thư mục
`dfbin/<target-triple>/<hash>` duy nhất, vì `ort-sys` đọc `CARGO_NET_OFFLINE` là skip-download nên
không tự link bản prebuilt đã cache; quyết định 3 (offline, từ chối có tên) giữ nguyên.

**Node twins không mang resource này.** `src/runner/dispatch/confinement/**` là test-only, golden
vector của chúng dùng đường dẫn cố định không tồn tại nên giữ nguyên từng byte, và plan
`261124-1853-confinement-to-rust` xoá chúng; cửa sống của cơ chế này là
`packages/execution/engine/src/confinement/policy/resolver.rs`.

### 9.5 Build directory của worktree — build ra đĩa, không ra `/tmp` của lồng

Mỗi launch bị confine có `/tmp` riêng (khi đó là tmpfs trong RAM, nay trên đĩa, §9.1); cargo của một seat
không ghi được land target nên rơi về một target dưới `/tmp` đó (2026-12-06: 14 GB, OOM killer giết một lần
release check).

Resolver thêm resource `seat-cargo-target` cho **seat assignment có grant `workspace` ghi được** mà workspace là một
linked worktree, và cho **head có grant `build-target`** (đúng một worktree của grant `linked-worktree`): bind
`<project>-worktrees/targets/<tên worktree>` đọc-ghi và đặt `CARGO_TARGET_DIR` về đó. Tên do Convention đặt
(`worktree_build_directories`): worktree nằm ngoài thư mục worktrees, hoặc tên bắt đầu bằng `head-` / `gate-`, có
thêm digest của đường dẫn ở trước, nên không worktree nào gọi được thư mục của head hay của gate. Biến của resource
thắng biến của invocation, nên một `CARGO_TARGET_DIR` dưới `/tmp` bị thay; kết quả ghi giá trị bị thay ở trường
`replaces`. Resource xếp cuối để mask nào phía trên cũng không phủ được target. Thư mục được tạo từng thành phần,
không qua link, ngoài mọi root cấm, có `CACHEDIR.TAG`; không làm được thì không có resource, launch không bị từ chối.
Không có linked worktree thì không có resource, và head quay về thư mục riêng của nó (§9.6). Phần còn lại của lồng vẫn
chỉ đọc.

- Cài đặt `runner.confinement.seatTarget` (mặc định `true`, owner chọn B' ở `q-447cqc3vz5`) tắt resource.
- **Thư mục mà gate tin không bao giờ vào lồng.** Land target, target của release check và thư mục `gate-<tên>` của
  pre-land verify không bind cho launch nào, và cửa tạo worktree từ chối đường dẫn dưới `targets/`. Dọn do
  `cleanup.ttlDays`, `cleanup.seatTargetBudgetGb` và `cleanup.diskFreeFloorGb` giữ.
- Ngoài lồng: host đặt `CARGO_TARGET_DIR` này, đè lên giá trị thừa kế, cho verify của một unit và cho tool job trong
  linked worktree (`build_target_env`, `packages/execution/engine/src/unit_run/verify.rs`), và
  `point_cargo_at_own_target` (`packages/execution/checkout/src/provision.rs`) ghi cùng đường dẫn vào
  `.cargo/config.toml` của worktree mới. Trong checkout chính không đặt gì.
- **Lịch sử quyết định (2026-12-29).** Một thư mục dùng chung cho mọi worktree bị bỏ: cargo xét build theo mtime và đặt
  cùng tên cho crate của workspace ở mọi checkout, nên check của một worktree có thể compile với crate của cây khác
  (tái hiện được: `E0425` trên code cây đó không thiếu). Lý do có thư mục trên đĩa thì giữ: không build vào `/tmp` của
  lồng.
- Cùng cài đặt `seatTarget` thêm resource `seat-host-binary`: host binary (`FGOS_HOST_BIN` của host, không có thì
  executable đang chạy) bind **chỉ đọc** ở đường dẫn của nó và đặt `FGOS_HOST_BIN`, để Node test trong worktree
  nạp native door qua dev-host. Không cần đổi `bwrap.rs`. Chưa chạy live trong lồng; xem báo cáo
  `plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-15-seat-target.md`.

**Hộp thư ghi của test run — `seat-test-inbox`.** **Mọi seat assignment**, seat chỉ đọc cũng vậy
(`assignmentLaunchContext` có và không phải `session`), được bind đọc-ghi thêm đúng một thư mục:
`<fgosDir>/runtime/capacity/inbox`, không cần grant. Lý do: mỗi lần `fgos coding test run`, kể cả của worker bị
confine, phải để lại một bản ghi (số agent và pressure lúc chạy) cho máy tự học ngưỡng (plan
`261222-1321-free-agent-slots-per-machine`, tiêu chí 7). Owner duyệt ranh giới này ở `q-qb5hgxn2ia` (amendment 3 của
plan). Head session không nhận gì thêm.

- **Những gì worker ghi vào đó là không tin cậy** (untrusted): bên đọc kiểm từng file, giới hạn kích thước và
  khoảng giá trị.
- Thư mục dùng chung cho mọi seat, kể cả seat blind, nên nó là một kênh giữa các seat: `hostRead: blind` (§9.2)
  không đóng kênh này.
- Thư mục được tạo thật, từng thành phần, không qua symlink, và không bao giờ nằm trong machine-private root. Không
  làm được thì seat chỉ không có mount này; dispatch không bao giờ bị từ chối vì nó.

### 9.6 Build directory của head — một thư mục cargo ghi được cho mỗi role

Lệnh verify mà head tự chạy (`cargo test --workspace`; `npm test` build node addon bằng cargo) cần một cây build ghi
được. `.cargo/config.toml` (tracked) đặt `target-dir` vào `.fgos/runtime/land/cargo-target` của checkout chính, còn
sandbox chỉ đọc project và không bao giờ mở `.fgos`, nên cargo chết `Read-only file system` ngay ở khoá
`.cargo-build-lock` (chẩn đoán: `plans/261124-1853-confinement-to-rust/reports/cage-diagnosis.md`, nguyên nhân A; cùng
thiết lập bind ghi + `CARGO_TARGET_DIR` đã chạy xanh `confinement_policy`, `confinement_driver`, `confinement_request`
và link toàn workspace).

Resolver thêm resource `head-cargo-target` **không cần grant** (cùng loại `toolchain-cache`): chỉ cho launch kiểu
`session` (`assignmentLaunchContext.kind == "session"`), khoá theo `session.role`.

- **Đường dẫn**: `<project>-worktrees/targets/head-<role>`, với `<project>` là cha của `fgosDir`. Đĩa thật, ngoài
  `.fgos`, `.git`, release, mọi machine-private root và confinement root, không bao giờ là `/tmp` (tmpfs của sandbox),
  không trùng `~/.cache/forgent-cargo-target` hay target của land door. Ký tự ngoài `[A-Za-z0-9-]` của role bị
  thay bằng `_`, nên khoá chỉ là một tên thư mục, không bao giờ là bước đường dẫn. Resolver tạo từng thành phần một,
  không qua symlink (symlink ở bất kỳ thành phần nào bị từ chối `confinement-grant-invalid`); đường dẫn rơi vào một
  root mà grant không bao giờ mở thì không có resource.
- **Bind** `--bind` ghi trên chính đường dẫn đó, và resource tự mang `CARGO_TARGET_DIR=<đường dẫn>` (env thắng
  `.cargo/config.toml`). Xếp sau `toolchain-cache`; `CARGO_HOME`, `RUSTUP_HOME`, `ORT_LIB_PATH` giữ nguyên chỉ đọc.
- **Ổn định qua các lần xoay head**: khoá theo role, không theo attempt hay thế hệ, nên head kế tiếp của role đó
  gặp lại cây build đã ấm. Hai head đồng thời cùng role dùng chung và tuần tự hoá qua khoá build của cargo.
- **Dọn**: dùng cửa sẵn có `fgos worktree targets [--reap]` (`packages/distribution/rust/src/targets.rs`): thư mục
  nằm đúng chỗ nó liệt kê (`<worktrees>/targets/head-<role>`). Thư mục này là một loại target được giữ
  (`TargetKind::Head`, `head_dirs`), có ngân sách riêng `cleanup.headTargetBudgetGb` (mặc định 15,
  `core/config-standard/cleanup.yaml`): khi không tiến trình nào dùng và vượt ngân sách, nó được cắt cùng các target
  được giữ khác (land, release-check, seat), kết quả nêu trong `headTargets`; thư mục đang có tiến trình dùng được
  giữ nguyên (`in-use`). `--reap` xoá cả thư mục head khi không tiến trình nào dùng và không có gì được build trong đó suốt `cleanup.ttlDays` ngày (phần sót sau crash). Khi vai trò kết thúc hẳn, `session stop` xoá thư mục này ngay (session-host spec §8.9); xoay head giữ nguyên.

**Addon đã stage (2026-12-21, p-na6mvie6vs):** `npm test` trong head cần addon + host đã stage tại `.fgos/runtime/git-addon/<checkout>/<digest>`, nơi lồng chỉ đọc. `scripts/run-tests.mjs` dùng lại bản stage còn tươi (cùng digest nguồn); nếu không có thì dừng với `git-addon-unavailable` nêu thư mục và lệnh `node scripts/git-addon.mjs` (chạy ngoài lồng). Không nới đường ghi nào của lồng; bản stage đổi digest sau mỗi lần land nên phải stage lại ngoài lồng trước khi head chạy test. Chưa kiểm sống trong head.

### 9.7 Chuỗi regenerate trong lồng — `runner.confinement.regenerateChain`

Khi `runner.confinement.regenerateChain` là `true` (mặc định `true` từ 2026-12-15 theo quyết định owner; trước đó mặc định `false`, owner question `q-t4msjydzwk` chọn A), write
seat của worker unit-run được cấu hình để chạy được **đúng** chuỗi `verify.regenerate.run` của effective config và
không nới thêm lệnh nào khác (read-only seat và head session không bao giờ nhận cấu hình này):

- Command của `verify.regenerate.run` đọc từ snapshot cấu hình hiệu lực (`project_snapshot`), không bao giờ chép
  cứng chuỗi lệnh trong mã nguồn.
- Cổng kiểm soát seat nằm ở `apply_regenerate_chain_to_resolved_command`
  (`packages/execution/engine/src/confinement/policy/regenerate.rs`, nhận `write_seat: bool`): chỉ áp dụng cho
  unit-run worker write seat (`HostExecution::for_write_seat(!seat.read_only)` trong
  `apps/fgos/src/wiring/unit_run_host/host.rs`), không áp dụng cho read-only seat và không bao giờ áp dụng cho
  head session (`session_attempt` giữ mặc định `write_seat: false`). Khi được bật cho write seat,
  `allow_regenerate_chain_in_args` (hàm xử lý args thuần, không có tham số seat) tách từng đoạn `&&` ngoài
  ngoặc đơn/kép của `verify.regenerate.run` và thêm một mục `Bash(<đoạn>)` cho mỗi đoạn vào `--allowedTools` của
  CLI invocation (không thêm `Bash(npm:*)` hay wildcard rộng hơn).
- Nếu `seatTarget` tắt, resolver vẫn bind `seat-host-binary` (`FGOS_HOST_BIN`) chỉ đọc cho seat ghi để `fgos`
  trong chuỗi chạy được. Một project tắt được bằng `regenerateChain: false`; khi đó seat không chạy chuỗi regenerate. Lý do mặc định bật: lớp giữ an toàn là lồng filesystem (seat chỉ ghi vào các path đã bind), còn danh sách lệnh trong lồng là lớp yếu; seat vốn đã chạy được code nó viết qua lệnh test, nên chuỗi regenerate không mở thêm quyền thực chất.

### 9.8 Ghi theo footprint của plan — `runner.confinement.planFootprintWrites`

Khi `runner.confinement.planFootprintWrites` là `true` (mặc định `true` từ 2026-12-15 theo quyết định owner; trước đó mặc định `false`, owner question `q-t4msjydzwk` chọn A)
và unit run mang `--plan <dir>` với `--writes` không rỗng, run door (`packages/execution/engine/src/unit_run/`)
dùng `effective_footprint` của plan (`fgos_supervision::portfolio::effective_footprint`) làm `writeScope` thay vì
chỉ `--writes` (không bao giờ cho phép ghi ngoài footprint của plan):

- Lúc settle, các đường dẫn đã sửa nằm ngoài `--writes` ban đầu (và không thuộc `outOfScope`) được ghi vào kết
  quả unit run dưới trường `selfWidened` (mảng chuỗi đã sắp xếp, repo-relative) và gắn vào `settlement` /
  `unit-summary.json`.
- Run không có `--plan`, run chỉ đọc, hoặc khi `planFootprintWrites` là `false` giữ nguyên hành vi cũ (không có
  `selfWidened`, mọi đường dẫn ngoài `--writes` bị từ chối).

### 9.9 Transcript của project cho coach và observer — `project-transcripts`

Grant `{ resource: 'project-transcripts', access: 'read', scope: 'dispatch', drafts: '<tên>' }` cho một head đọc
transcript Claude Code của chính project này, chỉ đọc, và ghi đúng một thư mục nháp riêng. Quyết định: owner trả lời A
cho câu hỏi `q-njdhpfyb64` (2026-12-18 10:02, plan `261218-1003-coach-transcript-read-grant`): grant hẹp, chỉ cho
persona coach, không file login hay credential nào, không project khác. Grant này cũng phục vụ persona `observer`
(owner trả lời A cho câu hỏi `q-sateqsc5jb`, 2026-12-29, plan `261229-1144-on-demand-observer`).

- **Bind gì.** Mỗi thư mục transcript của project và của các worktree của nó (`project_transcript_dirs` trong
  `packages/observe/rust/src/sources/claude_transcripts.rs`, cửa khám phá duy nhất: `projects/<project mã hoá>`, của
  từng worktree đã đăng ký và `projects/<project mã hoá>--claude-worktrees-*`; `memory/` nằm trong đó), trong mọi thư
  mục config Claude của máy, `--ro-bind` trên chính đường dẫn thật của nó. Thư mục config là: các login store của
  input resolver, các login store của account inventory (`machine_login_stores` trên mục `runner` của project, vì
  input của launch không mang chúng) và `<home>/.claude`; chỉ những thư mục có `projects/` thật (store của CLI khác
  rơi ra), khử trùng sau real path.
- **Không bind gì.** Không thư mục project khác, không `.credentials.json` hay file nào khác của store, không chính
  store. Store nằm trong `{home}/.fgos/private` (§9.3) vẫn bị che; transcript được bind lại sau mask, giống
  `launch-program`. Thư mục transcript là symlink hoặc không nằm ngay dưới `<config>/projects` bị từ chối
  `confinement-grant-invalid`.
- **Thứ tự.** Sau mọi mask machine-private và sau `head-cargo-target`; driver bwrap xếp mount nằm trong vùng che sau
  `--tmpfs` của vùng đó. `project-transcripts` thuộc `BOUND_BACK`, nên mount của nó không bị từ chối
  `machine-private-hides-workspace`.
- **Thư mục nháp.** `<fgosDir>/observe/private/<drafts>`, tạo qua cửa `ensure_private_dir`
  (`packages/observe/rust/src/private_detail.rs`): `.gitignore` chứa `*` của private store được ghi trước, thư mục
  mode 0700, từng thành phần không qua symlink. Bind `--bind` (ghi). `drafts` phải là tên trần `[a-z0-9-]+`; tên sai,
  symlink ở `observe`, `private` hay `<drafts>`, hoặc thư mục nháp nằm trong một machine-private root hay confinement
  root bị từ chối `confinement-grant-invalid`.
- **Env.** Resource nháp mang `FGOS_TRANSCRIPT_CONFIG_DIRS` = các thư mục config đã cho ít nhất một bind, nối bằng
  `:` (rỗng khi chưa có transcript nào; hằng `TRANSCRIPT_CONFIG_DIRS_ENV`). Project chưa có transcript không phải lỗi.
- **Ai được.** Chỉ launch kiểu `session` (`assessBwrap` từ chối grant này cho mọi launch khác, như `mailbox-record`),
  và chỉ persona mà bảng head permission cho: `coach` và `observer` (session-host spec). `access` khác `read` bị từ chối.
- **Giới hạn đã chấp nhận.** Worktree mới xuất hiện sau khi head khởi động thì thư mục transcript của nó không được
  bind trong lần chạy đó; lần chạy sau bind.

## 11. Proof và Definition of Done

### 11.1 Contract tests

- Schema từ chối key lạ, backend instance/driver type lạ, driver config sai,
  policy thiếu và override hạ policy.
- Project-over-global merge được validate lại.
- Project config không thể định nghĩa hoặc override machine backend instance.
- Mọi capability resolve thành policy ID hoặc explicit `unconfined`.
- Backend không cover required control/grant phải refuse.
- Network filter/override, grant coverage và resource readiness tuân bảng §8.7.
- Fingerprint/receipt/channels đúng closed schema; stale proof phải refresh pass
  trước required spawn, refresh fail/timeout thì refuse.

### 11.2 One-door tests

- Import/static test chứng minh production caller không gọi executor adapter
  execute function trực tiếp.
- Cả `spawnWorker` và `executeExecutorCli` đi qua cùng facade.
- Adapter fake chỉ nhận prepared invocation.
- Throw trong resolve/assess/compile/prepare tạo zero spawn.
- Preferred thiếu backend/needs và partial coverage tuân §8.2, không fallback
  invocation gốc sau prepare failure.
- Crash giữa allocation intent và prepare completion được replay/reap
  idempotent; không cleanup execution còn sống hoặc remote chưa rõ liveness.
- Collect failure giữ artifact/resource; cleanup failure không xóa agent result.

### 11.3 Behavior probes

Probe phải nằm trong repo và chạy lại được. Với default bwrap, probe chứng minh:

- ghi vào `run-output` của chính dispatch thành công;
- host-write-denied: ghi vào cwd/repo root bị chặn;
- workspace-write: workspace được cấp ghi được, ngoài grant vẫn bị chặn;
  probe riêng Git metadata ownership và commit readiness;
- ghi vào run directory của dispatch khác bị chặn;
- private home ghi được nhưng real host home bị chặn;
- descriptor ghi ngoài grant không được kế thừa; stdio chỉ qua output channel
  được quản lý; attestation công bố host IPC/network ngoài phạm vi đúng §4;
- `executor-credentials` grant đọc được nhưng không ghi được;
- host read và network vẫn khả dụng, để chứng minh attestation không overclaim;
- mỗi machine-private root (§9.3) không đọc được dưới từng built-in policy, kèm falsifier.
- grant `project-transcripts` (§9.9): transcript của project trong một login store bị che đọc được,
  `.credentials.json` cạnh `projects/` và project khác thì không, thư mục transcript chỉ đọc, thư mục nháp ghi được,
  `FGOS_TRANSCRIPT_CONFIG_DIRS` nêu đúng store (`confinement_driver::project_transcripts_probe`).

Probe input/assertion độc lập với declarative claims. Thay đổi dependency trong
proof profile bắt buộc refresh probe tương ứng theo §6.6; readiness recipe
provider thay đổi không invalidate backend proof không liên quan.

### 11.4 Observability

- Pin posture của cả 17 executor hiện tại.
- Pin exact write grant của ba executor bwrap.
- Có falsifier đỏ khi thêm executor bwrap thứ tư mà không khai báo.
- Event/run record lưu `confinement-attestation.v1` và mismatch.
- Log stdout/stderr không chứa credential value.

### 11.5 Doctor/setup

Mỗi backend driver đăng ký check schema/capability và mỗi machine-registry
instance được `fgos doctor` kiểm tra: binary hoặc runtime khả dụng, platform
support, namespace/mount prerequisite, runDir writable, credential source
readable và probe freshness. `fgos setup` (đã gỡ trong 12f8a187a) tạo/fill missing backend instance
trong machine registry mà không ghi đè custom value; shared project/global
config vẫn giữ precedence hiện hành. Doctor report phân biệt rõ `configured`,
`disabled`, `unavailable` và `ready`.

## Current settled facts and deferred items

### 13.1 Pane herdr bị confine cho agent không phải claude: công thức, lịch sử, vì sao từng bị quên

*(Từ 2026-11-12 claude cũng theo công thức này: điểm 4.)*

**Công thức (đã chạy thật, Request-to-Run P6):** một invocation `herdr-spawn` có `confinement.backend: bwrap` giữ trạng thái của agent trong một private home thay vì thư mục account thật (đang read-only dưới posture):

1. `credentialStore: { use: <codex | pi | omp | claude>, homeEnv: <CODEX_HOME | PI_CODING_AGENT_DIR | CLAUDE_CONFIG_DIR>, files?: [...], sessionDir?: <thư mục session trong home> }` trên invocation (cùng dạng `codex-cli-bwrap`; runner.md RUL105 (an invocation declares the login store it reads)). Một hàm (`credentialStoreOf`) đọc nó cho mọi nơi dùng; invocation không khai thì không đọc store nào (nhánh suy từ `resourceBindings` đã bị xoá, schema không còn mô tả `resourceBindings`).
2. Login của account đến từ inventory toàn máy `runner.llmAccounts.<pool>.<account>.credentialStore` (thư mục login cho mỗi CLI, trong `~/.fgos/private/accounts.yaml`; `runner.providers.<provider>.accounts` đã retired, config door từ chối tên `config-key-retired`) (RUL65b của `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules`); runner suy ra từ đó nguồn credential: kind `codex-home` (`auth.json`) cho store `codex`, `home-files` (danh sách file do invocation khai, copy owner-only, fail closed) cho store khác — driver `packages/execution/engine/src/confinement/driver/bwrap.rs` copy vào private home trước khi spawn, theo `credentialStore.files` của invocation nếu có, không thì theo danh sách của account. **Luật chép (2026-10-19, thay luật "thiếu một file thì từ chối"):** file có mặt thì chép, file vắng thì bỏ qua, không file nào có mặt thì từ chối `credential-provisioning` (`credential-store-empty`); symlink treo hay trỏ ra ngoài home, file không thường, đường dẫn có `..` vẫn bị từ chối. Invocation không khai store thì không được chép gì dù account nào được lease (bài học `569f72d3b`), và `assessBwrap` từ chối policy không cấp `private-home` cho invocation đọc store. Account có thể khai `credentialSources` (một store cho mỗi CLI, key là `credentialStore.use` của invocation); request của Authority (`buildConfinementRequest`) chọn store theo khoá đó, và khoá không có store thì bị từ chối trước khi worker chạy (runner.md RUL80 (account trước, CLI sau: một login store cho mỗi CLI)). Không mount thư mục account thật, không bypass flag thay sandbox.
3. Trust của workspace ghi vào store trong private home (`herdr-round.mjs` `trustStorePaths`), dẫn xuất từ store account thật — store của chính account được lease (credential source mà Authority chuyển cho adapter qua `trustAccountSource`), không phải account mà env tĩnh của invocation chỉ tới (runner.md RUL78 (a confined pane reads its folder trust from the leased account's own store)); với codex, trust từng hook của `<cwd>/.codex/hooks.json` (`[hooks.state."<đường dẫn tuyệt đối>:<event>:<nhóm>:<handler>"] trusted_hash`, băm theo luật của codex, ghim bằng test) được gieo cùng lúc, chỉ vào config của private home (không bao giờ vào config thật của account; private home bị xoá sau dispatch nên không có bước gỡ) và chỉ khi gốc repo đã được người dùng tin; với claude, các MCP server do `<cwd>/.mcp.json` khai báo được duyệt riêng cho tiến trình worker bằng `--settings` (`enabledMcpjsonServers`, thêm vào args khi chuẩn bị worker invocation; không ghi file dùng chung), cũng chỉ khi gốc repo đã được tin; cả hai file là file trong worktree mà agent ghi được nên được đọc có giới hạn (`.codex/hooks.json` tối đa 1 MiB) qua cửa agent-file và không theo link: `.codex/hooks.json` là symlink thì bị từ chối (`unreadable-store`) thay vì được theo như trước; `fgos doctor` check `confined-pane-accounts` báo invocation confine nào đọc store mà account không có file nào của store đó (agent sẽ khởi động chưa đăng nhập), và ghi chú file vắng.
   Settled facts about the codex hook hash (captured from codex 0.166.0 in a scratch home, kept as fixtures in `packages/run-supervisor/rust/tests/controller_trust_store.rs` (`every_recorded_trust_store_call_answers_and_writes_as_node_did`)): `commandWindows` is never hashed (codex hashes the platform's command, so on linux it hashes as the same hook without the field; the windows case, where `commandWindows` replaces `command`, follows codex's source and is unmeasured on windows); Stop and UserPromptSubmit groups lose their `matcher` before hashing; a linked worktree loads hooks from the owning repo root's `.codex/hooks.json`, not its own, so both files are seeded; every hook not seeded is named in the run's `hookTrustSkipped` note; and an unseeded hook ends the seat as needs-setup because the codex screen profile recognises "Hooks need review".
4. **claude (2026-11-12, quyết định 86 Q2).** `claude-cli-bwrap` và `claude-herdr-bwrap` khai `credentialStore: { use: claude, homeEnv: CLAUDE_CONFIG_DIR, files: [".credentials.json"], sessionDir: projects }`: `CLAUDE_CONFIG_DIR` trỏ vào private home, nơi chỉ có bản chép `.credentials.json` của account được lease (0600, thư mục 0700, xoá cùng home); không có `~/.claude.json`, `settings.json`, hook hay skill của người dùng. Account khai store của mình là `credentialSources.claude: { kind: home-files, home: <thư mục config của một login claude riêng của fgOS dưới ~/.fgos/private, tạo bằng `CLAUDE_CONFIG_DIR=<thư mục> claude /login`; không bao giờ ~/.claude của người dùng>, files: [.credentials.json] }`. Quy tắc này nay được doctor `llm-accounts-default-login-home` cảnh báo cho mọi CLI của `CLI_LOGIN_HOMES` (store nằm đúng home login mặc định của CLI, kể cả qua symlink), và không bao giờ bị từ chối (owner 2026-11-18, người dùng một account vẫn chạy được fgOS): lease vẫn cấp bình thường. claude ghi session vào `projects/<đường dẫn cwd mã hoá>/<id>.jsonl` của home, và `finalize-home` giữ `projects/` (chỉ thư mục đó, không bao giờ file login). claude đọc trạng thái lần chạy đầu và folder trust từ `$CLAUDE_CONFIG_DIR/.claude.json`, nên pane claude có private config dir được gieo ở đó (`seedClaudeConfigTrust`, `herdr-round.mjs` `trustStorePaths`): `hasCompletedOnboarding`, theme và entry của workspace, dẫn xuất từ gốc repo đã được tin trong `~/.claude.json` thật, file thật không bị sửa; headless `-p` không cần file đó. Gia hạn login: token claude là chuỗi mờ, không mang claim tài khoản do provider ký, nên bản login claude được gia hạn trong private home chỉ được stage và giữ cho owner khôi phục tay, không bao giờ tự áp dụng (cách xử lý như xai); doctor `credential-copies-retained` liệt kê chúng. Host là bên duy nhất gia hạn login claude dùng chung giữa các head bị confine: refresh-ahead, dưới account lock, gia hạn kho khi đến hạn và đưa mọi home đang sống của account có login cũ hơn kho lên bằng kho qua cửa áp so-sánh-trước-khi-ghi (chỉ mục provider `claudeAiOauth` bị thay, khoá khác như `mcpOAuth` giữ nguyên; home có login mới hơn thì bỏ qua; home chỉ được đọc qua cửa agent-file nên symlink, FIFO hay file quá lớn bị bỏ qua và nêu trong `left_behind`; home đã biến mất không bao giờ được tạo lại). Ngoài cửa sổ gia hạn, bước đẩy vẫn chạy khi có home cũ hơn, nhận ra bằng kiểm tra không khoá. Claude CLI đọc lại `.credentials.json` trong phiên (đo 2026-12-01, `plans/261201-0831-heads-follow-new-release-and-own-login/reports/phase-02-claude-reread.md`) nên login được đẩy có hiệu lực mà không cần rotation; CLI vẫn tự gia hạn sau một 401 từ server. Layout `claude-config-credentials-json` đọc `.credentials.json` ở thư mục config; layout `claude-credentials-json` (`.claude/.credentials.json` dưới HOME) vẫn được đọc cho harness live của mailbox. Bản chép mang cùng refresh token với nguồn, nên seat claude bị từ chối trước khi chạy (`login-expires-before-seat-timeout`, driver `bwrap.mjs`) nếu access token của nguồn còn ít thời gian hơn timeout của seat (timeout mặc định `DEFAULT_SEAT_TIMEOUT_MS` khi request không nêu): seat không bao giờ tự gia hạn trong home. Giới hạn đã biết: timeout dài hơn cửa sổ refresh-ahead (60 phút hoặc timeout probe cộng lề) có thể bị từ chối cho tới khi nguồn được gia hạn. Không có account `claude` trong inventory thì seat khởi động trong home trống, chưa đăng nhập: doctor `confined-pane-accounts` báo fail.

5. **pi: chặn `max_tokens` của seat (2026-12-08, đo với pi 1.4.0).** `pi --help` không có cờ hay biến môi trường nào giới hạn token đầu ra; pi gửi `max_completion_tokens` bằng giá trị `max-out` của model (đo: `deepseek/deepseek-v4-flash` gửi 943717). Với tài khoản OpenRouter còn ít số dư, yêu cầu "tới 943717 token" bị từ chối 402 ("requires more credits, or fewer max_tokens") cho mọi request, dù seat chỉ cần vài nghìn token. Cách chặn duy nhất là `models.json` của chính account (file đã nằm trong `credentialStore.files` của `pi-cli-bwrap` và `pi-herdr-bwrap`, nên được chép vào private home): `modelOverrides.<model id>.maxTokens` trong khối của provider. Đo: với `{"providers":{"openrouter":{"modelOverrides":{"deepseek/deepseek-v4-flash":{"maxTokens":4096}}}}}`, `pi --list-models` hiện `max-out 4.1K` và request gửi đi mang `"max_completion_tokens":4096`. Các model seat pi dùng theo `core/config-standard/runner.yaml` (`modelPools.deepseek`): `deepseek/deepseek-v4.1-flash` và `deepseek/deepseek-v4-pro`; mỗi id phải khớp đúng id trong `pi --list-models` của máy (override cho id không có trong danh sách không có tác dụng), ví dụ:

   ```json
   {"providers": {"openrouter": {"modelOverrides": {
     "deepseek/deepseek-v4.1-flash": {"maxTokens": 16384},
     "deepseek/deepseek-v4-pro": {"maxTokens": 16384}
   }}}}
   ```

   `models.json` là file của chủ account (`~/.pi/accounts/<account>/models.json`): fgOS chỉ chép nó, không bao giờ ghi, và repo không mang giá trị mặc định. Bằng chứng và cách đo: `plans/261208-1153-p1-stability-and-ci-group2/reports/pi-facts.md`.

**Lịch sử (để khỏi suy ra lại):** `5a42bc376` (2026-09-11) `codex-bwrap` cli-spawn có private-home→`CODEX_HOME`; `569f72d3b`, `a1a966ff2`, `ec6a0745d` (09-16, rotator slice 1 thay `FGOS_CODEX_CREDENTIAL_HOMES`) chuyển credential sang inventory (khi đó chỉ `codex-home`). `c54c1888b`, `8c4b4aeeb`, `2cff7102a` (09-11..18) đưa launch confine của herdr-spawn qua Authority — chứng minh bằng worker giả và claude. `e37f8225d` (09-21, H8) từ chối `credential-provisioning-unsupported` cho adapter khác cli-spawn; lý do chỉ nằm trong comment code và `plans/reports/dispatch-execution-engine-architecture-review-260920.md`. `e7bd9b418`, `a9fc61324` (09-17) gộp/đổi tên executor id (`codex-bwrap` thành `openai`/`codex-cli-bwrap`), `5bbd066cd` xoá `claude-herdr`/`pi-herdr` "dormant" nên grep theo tên cũ không còn ra. `cfd670c43` (2026-10-01) áp posture lên mọi invocation herdr nhưng không kèm binding: codex/pi/agy chết ngay lúc khởi động (state dir read-only). 2026-10-19 (đợt model pool B2): binding chung `resourceBindings` được thay bằng `credentialStore` trên invocation, khoá chọn store là `use` thay vì tên lệnh, và id invocation bỏ tên account (`codex-herdr-fgovn` thành `codex-herdr`).

**Vì sao từng bị quên:** (a) cách làm nằm trong commit và trong spec dưới nhãn "Codex bwrap" nên đọc như chuyện riêng của cli-spawn; (b) ngoại lệ H8 loại herdr-spawn không có trong spec; (c) id executor bị đổi tên, tìm theo tên cũ không thấy; (d) phase "facts" của kế hoạch chỉ hỏi về code hiện tại, không hỏi "trước đây đã có gì và vì sao bị bỏ". Bước kiểm tiền lệ nay nằm ở `AGENTS.md` ("Before touching code").

### 13.2 Login được gia hạn trong private home: bản chép là snapshot, bản mới hơn được ghi ngược

Private home nhận một **bản chép** của login, bị xoá sau dispatch. Hai điều đi kèm (chi tiết và luật ở `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules`, RUL75 (login xoay vòng được gia hạn một lần tại nguồn, trong bản chép fgOS giữ, và login được gia hạn trong private home được ghi ngược)):

- **Kho SQLite chép dạng snapshot.** File `agent.db` (omp) trong danh sách `files` được chép bằng `VACUUM INTO` qua `node:sqlite` — snapshot nhất quán, gồm cả phần còn nằm trong write-ahead log — thay vì chép file thô thiếu WAL; không có `node:sqlite` thì chép file như trước. Danh sách file được phép chép không đổi, thư mục account thật vẫn không bao giờ được mount.
- **Bản mới hơn được ghi ngược lúc xoá home.** Khi attempt được opt-in (caller truyền hàm gia hạn), driver bwrap trả đích ghi ngược (`credentialWriteBack`: provider, account, home nguồn, layout, runtime dir; chỉ tên và đường dẫn, không giá trị credential) về Confinement Authority, và Authority ghi nó vào mục private-home của descriptor finalization của attempt (dưới `runDir/protected/confinement-finalization/`, ngoài mọi grant). Đích **không bao giờ nằm trong home hay marker của home**: home được bind đọc-ghi vào sandbox nên agent sửa được cả hai. Marker chỉ nhận diện home, và cũng được đọc qua cửa agent-file (không theo link, không chờ pipe, file thường có giới hạn). Việc ghi ngược duy nhất là bước finalize-home của adopt (`finalizeAttemptHome`, `confinement/authority.mjs`): login trong home mới hơn login nguồn thì chỉ được **dàn** (staging) vào `pending/` với tên đánh dấu nguồn agent (`<ts>-agent-<pid>-<hex>`), không bao giờ áp ngay (từ 2026-11-06, quyết định HARDEN 62 A8). Refresh-ahead kế tiếp áp bản đó dưới lock của account chỉ khi nó chứng minh được account: account là claim do provider ký trong access token (Codex và mục `openai-codex` của pi/omp); bản chép được làm thành bản riêng, CLI đổi refresh token của chính bản chép, và chỉ cặp token mới nêu đúng account được thuê mới được áp. Bản nêu account khác bị bỏ (`credential-copy-refused`); bản không nêu account nào được provider ký (xai, claude) không bao giờ tự áp: nó nằm lại cho chủ máy khôi phục bằng tay và doctor liệt kê. Probe chạy trên bản riêng (`pending/.tmp-<pid>-<hex>`), `cwd` và `HOME` là thư mục đó, env chỉ `PATH`, `LANG`, `LC_ALL`, `TZ`, `TERM`, pi và omp chạy `--no-tools`; bản không gia hạn được sau hai lần vào `torn/` mà không làm nguội account. Home của dispatch ngoài cửa assignment (`removeConfinementDir`, `confinement/cleanup.mjs`) không bao giờ opt-in nên bị xoá không ghi ngược, bất kể marker nói gì. File login trong home (`auth.json`, `agent.db` và sidecar) được đọc qua cửa agent-file khi đánh giá và dàn bản chép: link, pipe, socket, device hay file quá lớn bị từ chối trước khi SQLite mở và bản chép đó bị coi là không có login. Luật chi tiết của bước dàn và áp (so sánh trước khi ghi, giới hạn `pending/`, `torn/`) nằm ở `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules`, theo RUL75 (login xoay vòng được gia hạn một lần tại nguồn, trong bản chép fgOS giữ, và login được gia hạn trong private home được ghi ngược). Nếu việc dàn thất bại, private home được giữ lại (một dòng stderr mã cố định) để lần finalize sau thử lại; mỗi lần thất bại được đếm trong **record chỉ host giữ** `<tempRoot>/<dispatchId>/attempt-home.json` (0600, thư mục dispatch 0700, không bind vào sandbox; giữ `attemptId`, `runDir`, `dispatchId`, `launchCommandId`, `home`, `credentialKept`), không trong marker agent sửa được (`credentialKept`; hai lần cách nhau dưới 15 phút chỉ tính một). Sau 5 lần home bị **giữ hẳn**. Từ 2026-11-06 (quyết định HARDEN 62 A7) home giữ hẳn có record được **tự giải lại**: `fgos doctor --fix` và cuối mỗi `finalizeAttemptHome` cùng temp root (`settleHeldCredentialHomes`) đọc đích từ descriptor finalization mà record chỉ tới, dàn login rồi xoá home, record và thư mục dispatch; refresh-ahead áp bản dàn qua cổng probe ở trên. Record được đọc `O_NOFOLLOW`, chỉ khi là file thường của uid này, một link, tối đa 64 KiB. Home không có record (do release trước đếm trong marker) vẫn giữ hẳn và chủ máy khôi phục bằng tay. File login hay sidecar không đọc được sau khi tiến trình của attempt đã hết là `home-unreadable`: home bị xoá, không giữ. Check `credential-copies-retained` của `fgos doctor` báo theo provider/account: home bị giữ hẳn (fail; có record thì nêu rằng `fgos doctor --fix` hay attempt kế tiếp cùng root sẽ giải nó, không có record thì nêu thư mục home và cách khôi phục bằng tay, không nêu account), home đang thử lại và các bản `pending/`/scratch quá một ngày (cảnh báo), bản dàn từ private home đang chờ cổng probe hay không nêu account được ký (cảnh báo, dòng riêng), bản agent bị gác vào `torn/` sau các lần gia hạn không ra gì (dòng riêng `set-aside`), và home v2 mà thư mục run không có cả `envelope.json` lẫn `attempt-intent.json` (fail, nêu attempt và cách khôi phục bằng tay, vì không bước finalize-home nào sẽ chạy cho nó); chỉ có số đếm và tuổi, không bao giờ in giá trị, và check không xoá gì. Provisioning Codex đóng kín (fail closed): `auth.json` là symlink trỏ ra ngoài home, hoặc `home` tương đối, làm dispatch thất bại trước khi worker chạy. Ghi ngược từ home về kho không đổi: login claude được gia hạn trong home vẫn chỉ được dàn, không bao giờ áp. Bước finalize-home gọi module gia hạn credential (`provider-credential-renewal.mjs`) và qua đó phụ thuộc vào provider capacity, chỉ để lấy account lock. Home không có mục `credentialWriteBack` trong descriptor được xoá không ghi ngược.
- **Refresh-ahead và login API-key của pi.** `auth.json` của pi không có mục `oauth` nào (login bằng API key) được đọc là `unsupported-layout` và refresh-ahead không in gì; mục `oauth` không có `expires` dạng số vẫn là `unexpected-shape`.

### 13.3 Pane Codex chạy `--no-daemon`: sandbox riêng của Codex phải tắt suốt phiên

**Quyết định (2026-10-13):** invocation `codex-herdr-fgovn` (từ 2026-10-19 là `codex-herdr`) truyền thêm `--no-daemon` cạnh `-s danger-full-access -a never`. bwrap là confinement; sandbox riêng của Codex phải tắt trong suốt phiên, không chỉ ở lượt đầu.

**Vì sao:** mặc định TUI của Codex (từ 0.160) không tự chạy phiên mà giao cho một app-server daemon dùng chung (`codex app-server --listen unix:// --managed-daemon`), cài vào `<CODEX_HOME>/packages/app-server-daemon/releases/<version>/` lúc khởi động, kèm một daemon-updater tự thay bản mới hơn. Cờ `-s` của TUI chỉ áp cho thread nó mở; một thread mà daemon mở lại sau khi bị thay thì chạy theo mặc định của config, mà với workspace đã được gieo trust thì đó là sandbox `workspace-write` của chính Codex. Sandbox đó dựng bwrap riêng, coi cwd là writable root và mkdir các mount che (`.codex`, `.aws`, ...) bên trong cwd; dưới `--ro-bind / /` của fgOS lệnh mkdir thất bại nên mọi lệnh hỏng trước khi chạy: `bwrap: Can't mkdir <cwd>/.aws: Read-only file system`. Với `--no-daemon` phiên chạy trong chính tiến trình TUI, mang `-s danger-full-access` đến hết, không có daemon/updater nào chạy ra từ private home.

**Bằng chứng:** sự cố thật ở run `unit-run-1791874482416-acccbfe0/panelist-2/1` (pane chạy codex 0.160.1, lệnh đầu chạy được, sau một lần turn bị ngắt thì daemon 0.162.1 xuất hiện trong private home và mọi lệnh hỏng với lỗi trên). Tái hiện cơ chế: dưới đúng mount fgOS dựng (`--ro-bind / /`, `--tmpfs /tmp`, private home và outbox writable), `codex sandbox -c sandbox_mode="workspace-write" -- <ghi outbox>` với cwd là checkout chính báo đúng `bwrap: Can't mkdir /home/vantt/projects/forgentX/.aws: Read-only file system` (worktree không có `.codex` thì báo `.codex`), còn `danger-full-access` ghi được outbox; `read-only` hỏng vì cách khác (`execvp codex-linux-sandbox`). Dispatch pane thật có `--no-daemon`: private home không có `app-server-daemon/` hay `packages/`, run settle, outbox có `report-1.md` và `result-1.json`.

**Chưa chứng minh:** sự kiện nào khiến thread trong sự cố chạy lại dưới `workspace-write` (giả thuyết mạnh nhất: daemon-updater thay 0.160.1 bằng 0.162.1 giữa run, chính việc thay thế làm ngắt turn, và thread được mở lại không mang `-s`). Tắt daemon loại bỏ cả nhánh này; ghi `sandbox_mode = "danger-full-access"` vào `config.toml` của private home là lớp phòng thủ thứ hai chưa làm (file đó do bước gieo trust ghi, và driver bwrap không được rẽ nhánh theo provider). Đường `codex exec` (`codex-cli-bwrap`) không dùng daemon nên không đổi.

### 13.4 Bypass chỉ trong sandbox của head (quyết định của owner, 2026-11-19)

Head thư ký (`head:secretary-*`) chạy claude cùng permission mode với các lead (`--dangerously-skip-permissions`), để SendMessage của peer tới nó không bị giữ chờ duyệt. Invocation `claude-herdr-bypass-bwrap` khai `permissionMode: bypass` cùng ba cờ `privateHome`, `isolatedSession`, `ownWorktree`; một quy tắc ghép (`evaluateBypassPairing`) vẫn là cửa duy nhất xét khai báo. Việc giao các control đó do `controlDelivery` (`bypass-pairing.mjs`) xét: khi confinement `required` có backend, backend giao home riêng và session, nên launch không tạo worker home hay worker session phía host; riêng một launch kiểu `session` mà policy `hostWrite: deny` thì được chạy ở main checkout (workspace của nó được giữ bởi policy và grant, không bởi worktree). Một worker ở repo root vẫn bị từ chối `own-worktree-unavailable`. Cờ chấp nhận bypass (`skipDangerousModePermissionPrompt`) được ghi vào thư mục config riêng của head, không bao giờ vào thư mục của operator. Chỉ persona `secretary` và `observer` chọn invocation này (`runner.personas.<persona>.prefer` trong standard); `observer` được thêm theo câu trả lời của owner ngày 2026-12-30 (q-2acj2wy24p: Approve), vì nó quan sát nhiều giờ liền mà không có ai ngồi bấm đồng ý. Persona khác giữ pane hỏi trước khi làm.

### 13.5 Grant của các head: nguồn duy nhất và kết quả kiểm sống

Nguồn duy nhất của grant theo persona là bảng `packages/session-host/contracts/head-permissions.v1.json` (đọc qua `fgos_session_host::permissions`); mục này không chép danh sách, khi lệch thì file đó thắng. Verb nằm ngoài grant bị từ chối `verb-not-granted`, thông báo nêu verb và role bị từ chối. Tham số và mã từ chối của từng verb qua socket: `packages/run-supervisor/contracts/head-request.v1.json`; ý nghĩa của các quyền phối hợp: [supervision/spec.md](../supervision/spec.md) 4.1.

- **Hình dạng của bảng**: mọi head có nhóm verb chung (gắn session, tự rotate, hỏi owner qua `questions`); `shaper` và `planner` thêm `land` và `ticket` trên thư mục ghi của mình; `lead` thêm `run`, `worktree create` trên thư mục plan của nó; thư ký (Miu) và supervisor là hai persona phối hợp, cùng một nhóm verb phối hợp (`supervisor raise`, `supervisor wake`, `run`, `metrics record`) và nhóm đọc portfolio (`supervisor plans|queue`, `slots`), cộng `session stop`. Miu không có `session read`, `session type`, `watcher tune`, `metrics prune`, `supervisor handled|done`; supervisor không có `questions answer` (chỉ thư ký mang câu trả lời của owner); thư mục ghi của supervisor là `plans` (file hàng và chỉ mục `plans/backlog.md` do `fgos backlog print` in ra, không sửa tay; nội dung hàng ghi qua `fgos backlog set`), của Miu thêm `plans/discussions`. `mailbox` và `peers` là boolean riêng của grant, không phải verb.
- **Verb chạy cục bộ trong sandbox** (không qua socket; host chỉ rẽ qua socket các verb của `confined_head_call` trong `apps/fgos/src/routing.rs`): `identity mint backlog`, `questions show`, `mailbox send`, `convention path`. `questions ask|ack|cancel|answer` cũng giữ cửa riêng của chúng và tự hỏi socket bên trong.
- **Thư của head bị confine đi qua socket (2026-11-30)**: hook của head gửi `session bind session` kèm cli profile dù sandbox không ghi được record mailbox; host đăng ký tên mailbox của head qua cửa register của core cho mọi CLI, từ pid và start time của agent đã bind; hook rút thư bằng `mailbox inbox --claim` được chuyển qua `FGOS_HEAD_REQUEST_SOCKET`. Vì vậy head không cần quyền ghi mailbox để nhận thư (lead cũng nhận được). **Phần còn lại, nói rõ không giấu:** grant `mailbox` (§9.1, grant `mailbox-record`) vẫn bind ghi hai đường dẫn của mailbox cho các head đang mang nó cho tới khi plan `261124-1853-confinement-to-rust` chuyển code bind; khi đó bind ghi mới được gỡ. Route do bảng permission quyết định: [session-host/spec.md](../session-host/spec.md) 8.1, đoạn "The permission table decides the confined route".
- **Bằng chứng kiểm sống đã có** (sandbox của Miu, head thế hệ 16, trước khi grant được nới): `TMPDIR=/tmp` ghi được, `identity mint backlog`, `questions list`, `questions show` chạy được (`show` kèm cảnh báo `questions.json: durable install failed ... Read-only file system` vì làm mới view trong cache chỉ đọc; kết quả vẫn đầy đủ); `questions answer <id lạ>` trả `question-unknown`; `session write --base` sai trả `write-base-stale`; `session start` persona lạ trả `persona-not-found`; `session start shaper --name <n>` mở được head shaper. Kết quả đó không chứng minh các quyền thêm sau đó.
- **Quyền phối hợp thêm sau đó**: proof pending live audit (chưa có kiểm sống từ sandbox của thư ký hay supervisor cho `session stop`, `supervisor raise|wake`, `run`, `session read|type`, `watcher tune`, `metrics record|prune`; cũng chưa kiểm `mailbox send`, `convention path`, `land`, `ticket`, `questions ask|ack|cancel`). Bằng chứng hiện có là test: `packages/session-host/rust/tests/permissions.rs` (bảng mong đợi theo persona) và `apps/fgos/tests/head_relay.rs` cùng các test của `packages/run-supervisor/rust/src/head_request.rs` (từng verb qua socket).

### 13.6 File chủ dự án nêu tên mà secretary không với tới (chủ dự án chọn A, 2026-12-20)

**Nguyên nhân (đọc từ code, hàng `p-vukyn5cg3p`).** Mọi head, kể cả secretary và shaper, được khởi động bởi cùng một đường `place_head` (`apps/fgos/src/wiring/head_session/start.rs`) thành một attempt bị confine; các persona chỉ khác nhau ở `writes`, `mailbox`, `peers` và `transcripts` của bảng quyền (`head-permissions.v1.json`), không khác ở lồng đọc hay thư mục tạm. Driver bwrap dựng argv bắt đầu bằng `--ro-bind / / --dev /dev --proc /proc --bind <tempRoot>/<dispatchId>/tmp /tmp` (`packages/execution/engine/src/confinement/driver/bwrap.rs`, phần dựng args sau `allocate_private_tmp`): cả cây host đọc được, nhưng `/tmp` là thư mục riêng của launch và rỗng. Một file dưới `/tmp/claude-<uid>/.../scratchpad/` của phiên khác (scratchpad là thư mục tạm của chính phiên Claude Code đó, §9.1) nằm trong `/tmp` của host, nên **mọi head bị confine đều không thấy nó**; chỉ phiên không bị confine (phiên của chủ máy, hoặc một agent mở tay ngoài `place_head`) mới đọc được. Đường dẫn đọc được từ shaper là điều chủ dự án báo; theo code, một shaper do `session start` mở có cùng `/tmp` riêng như secretary, nên nếu nó đọc được thì file đã ở đường dẫn khác hoặc shaper đó chạy không confine. Điều này chưa đo sống (không có head shaper nào được mở để thử trong đợt này).

**Quy tắc (chủ dự án chọn A trong chat 2026-12-20; câu `q-yn3yvgjer4`, trả lời trên store đang chờ).** Lồng của secretary **không đổi**: không mở scratchpad của phiên khác, vì `/tmp` riêng là chính điều ngăn một head thấy file tạm của phiên khác. Khi chủ dự án nêu một file secretary không với tới, secretary nói đúng một dòng rằng file đó ngoài tầm của cô, và xin chủ dự án đặt file dưới project (ví dụ `plans/reports/`) hoặc dán nội dung; cô không đoán nội dung. Skill: `core/skills/fgos-secretary/SKILL.md`.

### Tồn đọng mở (Open Deferred Items):

- **P04 M-3 (Inherited unconfined anchor overclaim):** Khi kế thừa anchor từ capability cha, một capability không khai báo confinement nhận attestation `unconfined` (explicit opt-out) thay vì `unknown`/`omitted`. Cần phân biệt rõ cờ thừa kế trong phase tiếp theo.
- **P03 NEW-1b/NEW-1c & P06 M2 (Thin attestation body):** Thân attestation của `enforced` chưa so sánh toàn diện invocation chạy thực tế với plan đã prepare; mảng `channels[]` vẫn mang chi tiết observe-mode.
- **P03 R4 (Reaper caller):** Hàm dọn dẹp thư mục tạm thành công chưa có caller định kỳ trong production.
- **Strict Mode Default:** `runner.confinement.strict` tiếp tục mặc định là `false`, giữ an toàn tương thích cho môi trường phát triển và chờ hoàn thiện các tồn đọng trên trước khi kích hoạt mặc định. Operator có thể bật `strict: true` khi đã thoả mãn `fgos doctor`.

## 14. Pointers hiện tại

- `src/runner/dispatch/cli.mjs`: hai seam trước adapter; `runDir` có tại đây. (retired; last at `85760c6f2`)
- `src/runner/dispatch/transport.mjs`: `resolveExecutorCommand`, adapter registry (retired; last at `85760c6f2`)
  và các adapter chỉ-supervised (`registerSupervisedOnlyAdapter`).
- `src/runner/dispatch/resolve.mjs`: resolve executor và fallback path. (retired; last at `85760c6f2`)
- `src/runner/dispatch/config.mjs`: validation của shape confinement cũ. (retired; last at `85760c6f2`)
- `src/runner/dispatch/herdr-round.mjs`: enforcement session/home hiện tại. (retired; last at `85760c6f2`)
- `src/setup/registrations.mjs`: doctor checks liên quan. (retired; last at `bebe5a70f5`; the rows are `apps/fgos/src/wiring/doctor/confinement.rs`)
- `.fgos/config.json`: các invocation bwrap (cli-spawn và herdr-spawn) khai `confinement.backend`; invocation confine có account khai thêm `credentialStore` (§13.1).
- `packages/execution/engine/src/confinement/policy/resolver.rs`: resource `head-cargo-target` (build directory cargo ghi được của mỗi role head, §9.6), resource `seat-cargo-target` và `seat-host-binary` (seat target dùng chung và host binary của dev-host, §9.5) và resource `toolchain-cache` — cargo home, rustup home và ort cache (`<home>/.cache/ort.pyke.io`) của chủ máy, chỉ đọc, kèm `CARGO_HOME`, `RUSTUP_HOME`, `CARGO_NET_OFFLINE`, `GIT_TERMINAL_PROMPT`, `ORT_LIB_PATH` (§9.4).
- `docs/platform/runner/contracts/routing-handoff.md`: worktree containment không phải sandbox.
